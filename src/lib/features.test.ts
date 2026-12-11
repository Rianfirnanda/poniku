import { describe, expect, it } from "vitest";
import { netStep, newWatch, type NetEvent } from "./netlogic";
import { asUrl, kindOf, pathName, searchApps, siteName, withShortcuts } from "./shortcuts";
import { fromText, parseAnswer, toText } from "./summary";

/** Jalankan serangkaian pemeriksaan, satu tiap 8 detik, lalu kumpulkan kabarnya. */
function feed(samples: (number | null)[]) {
  let watch = newWatch();
  const events: NetEvent[] = [];
  samples.forEach((ms, i) => {
    const r = netStep(watch, ms, 1_000_000 + i * 8000);
    watch = r.watch;
    if (r.event) events.push(r.event);
  });
  return events;
}

describe("pantau internet", () => {
  it("baru dianggap putus setelah tiga kali gagal, dan tersambung setelah dua kali berhasil", () => {
    expect(feed([30, null, null, 30])).toEqual([]);
    expect(feed([30, null, null, null, null])).toEqual([{ type: "down" }]);
    expect(feed([30, null, null, null, 40, 40])).toEqual([{ type: "down" }, { type: "up", seconds: 32 }]);
  });

  it("diam bila sejak awal tidak pernah bisa memeriksa", () => {
    expect(feed([null, null, null, null, null])).toEqual([]);
  });

  it("memberi tahu lambat sekali saja", () => {
    expect(feed(Array(20).fill(900))).toEqual([{ type: "slow", ms: 900 }]);
    expect(feed([30, 30, 2000, 30, 30, 30, 30])).toEqual([]);
  });
});

describe("tombol cepat", () => {
  it("mengenali alamat situs", () => {
    expect(asUrl("youtube.com")).toBe("https://youtube.com");
    expect(asUrl("https://mail.google.com/mail")).toBe("https://mail.google.com/mail");
    expect(asUrl("bps.go.id/id")).toBe("https://bps.go.id/id");
    expect(asUrl("kalkulator")).toBeNull();
    expect(asUrl("visual studio")).toBeNull();
    expect(siteName("https://www.youtube.com/feed")).toBe("Youtube");
  });

  it("membedakan jenis tujuan dan tidak menggandakan tombol", () => {
    expect([kindOf("app:Chrome"), kindOf("https://a.com"), kindOf("C:\\data")]).toEqual(["app", "web", "file"]);
    expect(pathName("C:\\Menu\\Word.lnk")).toBe("Word");
    const one = withShortcuts([], [{ name: "A", target: "app:A" }]);
    expect(withShortcuts(one, [{ name: "A", target: "app:A" }, { name: "B", target: "app:B" }, { name: "B", target: "app:B" }]).map((s) => s.name)).toEqual(["A", "B"]);
  });

  it("mendahulukan aplikasi yang namanya diawali kata yang diketik", () => {
    const apps = [{ name: "Google Chrome" }, { name: "Chrome Remote Desktop" }, { name: "Word" }];
    expect(searchApps(apps, "chrome").map((a) => a.name)).toEqual(["Chrome Remote Desktop", "Google Chrome"]);
    expect(searchApps(apps, "  ")).toEqual([]);
  });
});

describe("rangkuman rekaman", () => {
  it("membaca jawaban AI walau dibungkus teks lain", () => {
    const raw = 'Berikut:\n```json\n{"points":["- Anggaran disetujui"," "],"tasks":["Rian kirim laporan Jumat"]}\n```';
    expect(parseAnswer(raw)).toEqual({ points: ["Anggaran disetujui"], tasks: ["Rian kirim laporan Jumat"] });
    expect(parseAnswer("maaf, saya tidak bisa")).toBeNull();
    expect(parseAnswer('{"points":[],"tasks":[]}')).toBeNull();
  });

  it("tersimpan sebagai teks dan bisa dibaca lagi", () => {
    const s = { points: ["Satu", "Dua"], tasks: ["Tiga"] };
    expect(toText(s)).toBe("Ringkasan\n- Satu\n- Dua\n\nTugas\n- Tiga\n");
    expect(fromText(toText(s))).toEqual(s);
    expect(fromText(toText(s, true).replace(/\n/g, "\r\n"))).toEqual(s);
    expect(fromText(toText({ points: [], tasks: ["Tiga"] }))).toEqual({ points: [], tasks: ["Tiga"] });
  });
});
