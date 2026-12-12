// Penjaga performa: poni yang diam tidak boleh terus meminta bingkai baru.
// Membangun tampilan seperti yang dikirim ke pengguna, membukanya di browser tanpa kepala dengan
// Tauri tiruan (mock.js), merekam pekerjaan halaman beberapa detik, lalu membandingkan jumlah
// bingkai, gambar, dan panggilan ke Rust per detik dengan batas.
// Dipakai di CI (.github/workflows/rilis.yml) dan bisa dijalankan sendiri: npm run perf
// Browser dicari otomatis (Chrome atau Edge); atau tentukan lewat CHROME_PATH.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import puppeteer from "puppeteer-core";

const DIR = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(DIR, "..", "..");
const VITE = path.join(ROOT, "node_modules/vite/bin/vite.js");
const PORT = Number(process.env.PERF_PORT ?? 4175);
const BASE = `http://127.0.0.1:${PORT}`;
const MOCK = fs.readFileSync(path.join(DIR, "mock.js"), "utf8");
const SECONDS = Number(process.env.PERF_SECONDS ?? 10);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// Kedipan dan lirikan mata memakai bilangan acak; dikunci supaya tiap pengukuran menghitung hal yang sama.
const SEED = `(() => {
  let a = 20261212;
  Math.random = () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
})();`;
// Bila diisi, tampilan yang sudah dibangun di folder itu dipakai (tanpa membangun ulang).
const PREBUILT = process.env.PERF_DIST;

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".webp": "image/webp",
  ".woff2": "font/woff2",
  ".woff": "font/woff",
  ".ico": "image/x-icon",
};

/** Server berkas sederhana untuk hasil bangunan; tanpa Vite, jadi cepat siap dan tidak ada HMR. */
function serve(dir, port) {
  const root = path.resolve(dir);
  const server = http.createServer((req, res) => {
    let rel = decodeURIComponent(new URL(req.url, "http://localhost").pathname);
    if (rel.endsWith("/")) rel += "index.html";
    const file = path.join(root, rel);
    if (!file.startsWith(root)) return void res.writeHead(403).end();
    fs.readFile(file, (err, data) => {
      if (err) return void res.writeHead(404).end();
      res.writeHead(200, { "content-type": MIME[path.extname(file)] ?? "application/octet-stream" }).end(data);
    });
  });
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(port, "127.0.0.1", () => resolve(server));
  });
}

/** Setiap keadaan beserta batas bingkai per detik yang masih wajar. */
const SCENARIOS = [
  {
    name: "poni menyingkir, tanpa musik",
    settings: { mascot: "eyes", eyeStyle: "round", autoHide: "always" },
    data: { noMedia: true },
    // Tidak ada yang bergerak: tidak ada bingkai, gambar, atau animasi sama sekali.
    max: { BeginMainThreadFrame: 0.5, FireAnimationFrame: 0, Paint: 0.5 },
  },
  {
    name: "poni menyingkir, musik diputar",
    settings: { mascot: "eyes", eyeStyle: "round", autoHide: "always", lyricsInNotch: false },
    data: {},
    // Waktu lagu, bilah kemajuan, dan lirik diperbarui sekali per detik walau poni tidak terlihat; itu wajar.
    // Batasnya hanya menangkap putaran gambar terus-menerus (sebelum 1.7.2: puluhan bingkai per detik).
    max: { BeginMainThreadFrame: 20, FireAnimationFrame: 0, Paint: 16 },
  },
  {
    name: "mata terlihat, kursor diam",
    settings: { mascot: "eyes", eyeStyle: "round", autoHide: "off" },
    data: { noMedia: true, cursor: { x: 700, y: 400 } },
    // Mata berkedip dan melirik sesekali, tiap gerakan beberapa bingkai. Sebelum 1.7.2 sekitar 20 bingkai per detik;
    // 60 berarti ada animasi yang tidak pernah berhenti.
    max: { BeginMainThreadFrame: 40, FireAnimationFrame: 40 },
    // Kursor diam: dibaca santai (sekitar 4 kali per detik), bukan rapat.
    maxCalls: { cursor_pos: 5 },
  },
  {
    name: "mata terlihat, mode hemat menyala",
    settings: { mascot: "eyes", eyeStyle: "round", autoHide: "off" },
    data: { noMedia: true, cursor: { x: 700, y: 400 }, eco: true },
    // Saat laptop sibuk mata berhenti mengikuti kursor dan tidak berkedip; lirikan langsung berpindah tanpa pegas.
    max: { BeginMainThreadFrame: 5, FireAnimationFrame: 4 },
    maxCalls: { cursor_pos: 0 },
  },
];

function findBrowser() {
  const candidates = [
    process.env.CHROME_PATH,
    "C:/Program Files/Google/Chrome/Application/chrome.exe",
    "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe",
    "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
    "C:/Program Files/Microsoft/Edge/Application/msedge.exe",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
  ];
  const found = candidates.find((p) => p && fs.existsSync(p));
  if (!found) throw new Error("Browser tidak ditemukan. Pasang Chrome atau Edge, atau isi CHROME_PATH.");
  return found;
}

/**
 * Merekam jejak browser selama sekitar `secs` detik. Hasilnya jumlah kejadian per detik menurut
 * lama rekaman yang sebenarnya, karena di komputer yang sibuk memulai dan mengakhiri rekaman bisa lama.
 */
async function record(page, secs) {
  const cdp = await page.createCDPSession();
  const events = [];
  cdp.on("Tracing.dataCollected", (e) => events.push(...e.value));
  const done = new Promise((r) => cdp.once("Tracing.tracingComplete", r));
  await cdp.send("Tracing.start", {
    transferMode: "ReportEvents",
    traceConfig: {
      recordMode: "recordContinuously",
      includedCategories: ["devtools.timeline", "disabled-by-default-devtools.timeline.frame", "cc"],
    },
  });
  const t0 = Date.now();
  await sleep(secs * 1000);
  const seconds = (Date.now() - t0) / 1000;
  await cdp.send("Tracing.end");
  await done;
  const count = {};
  for (const e of events) count[e.name] = (count[e.name] ?? 0) + 1;
  return (name) => (count[name] ?? 0) / seconds;
}

/** Berapa kali tiap perintah Tauri sudah dipanggil sejak halaman dibuka (dicatat oleh mock.js). */
const calls = (page) =>
  page.evaluate(() => {
    const total = {};
    for (const [cmd] of window.__calls ?? []) total[cmd] = (total[cmd] ?? 0) + 1;
    return { total, at: performance.now() / 1000 };
  });

async function openScenario(browser, s) {
  const page = await browser.newPage();
  await page.setViewport({ width: 760, height: 620, deviceScaleFactor: 1 });
  await page.evaluateOnNewDocument(`${SEED}\nwindow.__MOCK=${JSON.stringify({ settings: s.settings, data: s.data })};\n${MOCK}`);
  page.errors = [];
  page.on("pageerror", (e) => page.errors.push(e.message));
  await page.goto(BASE + "/", { waitUntil: "load", timeout: 120_000 });
  // Beri waktu agar animasi masuk selesai, font termuat, dan pembacaan kursor yang rapat di awal reda.
  await sleep(5000);
  return page;
}

const work = fs.mkdtempSync(path.join(os.tmpdir(), "cilukba-perf-"));
let server;
let browser;
let failed = false;
try {
  let dist = PREBUILT;
  if (!dist) {
    dist = path.join(work, "dist");
    console.log("Membangun tampilan...");
    execFileSync(process.execPath, [VITE, "build", "--outDir", dist, "--emptyOutDir", "--logLevel", "warn"], { cwd: ROOT, stdio: "inherit" });
  }
  server = await serve(dist, PORT);
  browser = await puppeteer.launch({
    executablePath: findBrowser(),
    headless: true,
    userDataDir: path.join(work, "profil"),
    args: ["--hide-scrollbars", "--force-color-profile=srgb", "--no-first-run", "--disable-background-timer-throttling"],
  });
  // Halaman pertama memanaskan berkas dan font; hasilnya tidak dihitung.
  await (await openScenario(browser, SCENARIOS[0])).close();

  for (const s of SCENARIOS) {
    const page = await openScenario(browser, s);
    const before = await calls(page);
    const read = await record(page, SECONDS);
    const after = await calls(page);
    const span = after.at - before.at;
    const rate = (name) => ((after.total[name] ?? 0) - (before.total[name] ?? 0)) / span;
    const bad = [];
    const line = [];
    for (const [name, limit] of Object.entries(s.max)) {
      const v = read(name);
      line.push(`${name} ${v.toFixed(2)}/dtk (batas ${limit})`);
      if (v > limit) bad.push(name);
    }
    for (const [name, limit] of Object.entries(s.maxCalls ?? {})) {
      const v = rate(name);
      line.push(`${name}() ${v.toFixed(2)}/dtk (batas ${limit})`);
      if (v > limit) bad.push(name + "()");
    }
    // Sekadar info: perintah ke Rust yang paling sering dipanggil.
    const busy = Object.keys(after.total)
      .map((n) => [n, rate(n)])
      .filter(([, v]) => v > 0)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 4)
      .map(([n, v]) => `${n} ${v.toFixed(1)}`);
    if (page.errors.length) bad.push("galat halaman: " + page.errors[0]);
    console.log(`${bad.length ? "GAGAL" : "lolos"}  ${s.name}: ${line.join(", ")}`);
    if (busy.length) console.log(`        perintah ke Rust per detik: ${busy.join(", ")}`);
    if (bad.length) {
      failed = true;
      console.log("  masalah: " + bad.join("; "));
    }
    await page.close();
  }
} catch (e) {
  console.error(e);
  failed = true;
} finally {
  await browser?.close().catch(() => {});
  server?.closeAllConnections?.();
  server?.close();
  try {
    fs.rmSync(work, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 });
  } catch {
    /* berkas sementara; sisanya dibersihkan sistem */
  }
}
process.exit(failed ? 1 : 0);
