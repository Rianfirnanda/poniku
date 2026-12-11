// Membangun berkas rilis: pemasang bertanda tangan, versi portable, dan latest.json
// yang dibaca Cilukba terpasang untuk memperbarui dirinya.
// Pakai: node scripts/rilis.mjs "keterangan singkat"
import { execSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const root = path.join(import.meta.dirname, "..");
const { version } = JSON.parse(fs.readFileSync(path.join(root, "src-tauri/tauri.conf.json"), "utf8"));
const key = process.env.TAURI_SIGNING_PRIVATE_KEY ?? path.join(os.homedir(), ".tauri", "cilukba.key");
if (!process.env.TAURI_SIGNING_PRIVATE_KEY && !fs.existsSync(key)) {
  console.error("Kunci pembaruan tidak ada: " + key);
  process.exit(1);
}

execSync("npx tauri build --config src-tauri/tauri.release.conf.json", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, TAURI_SIGNING_PRIVATE_KEY: key, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "" },
});

const release = path.join(root, "src-tauri/target/release");
const out = path.join(release, "rilis");
const setup = `Cilukba_${version}_x64-setup.exe`;
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });
fs.copyFileSync(path.join(release, "bundle/nsis", setup), path.join(out, setup));
fs.copyFileSync(path.join(release, "cilukba.exe"), path.join(out, `Cilukba_${version}_x64_portable.exe`));
fs.writeFileSync(
  path.join(out, "latest.json"),
  JSON.stringify(
    {
      version,
      notes: process.argv[2] ?? "",
      pub_date: new Date().toISOString(),
      platforms: {
        "windows-x86_64": {
          signature: fs.readFileSync(path.join(release, "bundle/nsis", setup + ".sig"), "utf8"),
          url: `https://github.com/Rianfirnanda/cilukba/releases/download/v${version}/${setup}`,
        },
      },
    },
    null,
    2,
  ),
);
console.log("Berkas rilis ada di " + out);
