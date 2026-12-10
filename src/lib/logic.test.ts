import { describe, expect, it } from "vitest";
import { computeTimes, nextPrayer, addDays, formatCountdown } from "./prayer";
import { evaluate, looksLikeMath, parseCurrency, parseNumber, formatNumber } from "./calc";
import { activeLine, cleanTrack, parseLrc } from "./lyrics";
import { renderMarkdown } from "./markdown";
import { normalize, DEFAULT_SETTINGS } from "./settings";
import { describe as weatherDescribe } from "./weather";
import { parseIcs, groupByDay, dayKey } from "./calendar";

const wib = (ms: number) =>
  new Intl.DateTimeFormat("en-GB", { hour: "2-digit", minute: "2-digit", hour12: false, timeZone: "Asia/Jakarta" }).format(ms);
const minutes = (hhmm: string) => {
  const [h, m] = hhmm.split(":").map(Number);
  return h * 60 + m;
};

describe("waktu sholat", () => {
  // Pembanding: Aladhan API metode 20 (Kemenag RI) ditambah ihtiyat 2 menit.
  const cases: [string, number, number, [number, number, number], Record<string, string>][] = [
    ["Jakarta", -6.2088, 106.8456, [2025, 1, 1], { fajr: "04:19", sunrise: "05:40", dhuhr: "11:58", asr: "15:25", maghrib: "18:12", isha: "19:29" }],
    ["Bengkulu", -3.7928, 102.2608, [2026, 12, 10], { fajr: "04:31", sunrise: "05:51", dhuhr: "12:06", asr: "15:32", maghrib: "18:16", isha: "19:31" }],
  ];
  for (const [name, lat, lon, [y, m, d], expected] of cases) {
    it(`cocok dengan jadwal Kemenag ${name} (selisih maks 1 menit)`, () => {
      const t = computeTimes(y, m, d, lat, lon, "kemenag", 2);
      for (const [k, v] of Object.entries(expected)) {
        const got = wib(t[k as keyof typeof t]);
        expect(Math.abs(minutes(got) - minutes(v)), `${k}: ${got} vs ${v}`).toBeLessThanOrEqual(1);
      }
    });
  }

  it("urutan waktu masuk akal untuk Bengkulu", () => {
    const t = computeTimes(2026, 12, 10, -3.7928, 102.2608, "kemenag", 2);
    const order = [t.imsak, t.fajr, t.sunrise, t.dhuhr, t.asr, t.maghrib, t.isha];
    for (let i = 1; i < order.length; i++) expect(order[i]).toBeGreaterThan(order[i - 1]);
    expect(t.fajr - t.imsak).toBe(10 * 60_000);
    const subuh = minutes(wib(t.fajr));
    expect(subuh).toBeGreaterThan(4 * 60);
    expect(subuh).toBeLessThan(5 * 60);
  });

  it("waktu berikutnya pindah ke Subuh besok setelah Isya", () => {
    const today = computeTimes(2026, 12, 10, -3.79, 102.26, "kemenag", 2);
    const tm = addDays([2026, 12, 10], 1);
    const tomorrow = computeTimes(tm[0], tm[1], tm[2], -3.79, 102.26, "kemenag", 2);
    const n = nextPrayer(today.isha + 60_000, today, tomorrow);
    expect(n.key).toBe("fajr");
    expect(n.at).toBe(tomorrow.fajr);
    expect(nextPrayer(today.dhuhr - 60_000, today, tomorrow).key).toBe("dhuhr");
  });

  it("menambah hari melewati akhir tahun", () => {
    expect(addDays([2026, 12, 31], 1)).toEqual([2027, 1, 1]);
  });

  it("hitung mundur dalam kalimat", () => {
    expect(formatCountdown(5 * 60_000)).toBe("5 menit lagi");
    expect(formatCountdown(92 * 60_000)).toBe("1 jam 32 menit lagi");
    expect(formatCountdown(120 * 60_000)).toBe("2 jam lagi");
  });
});

describe("kalkulator", () => {
  it("menghitung dengan urutan operasi yang benar", () => {
    expect(evaluate("2+3*4")).toBe(14);
    expect(evaluate("(2+3)*4")).toBe(20);
    expect(evaluate("2^3^2")).toBe(512);
    expect(evaluate("-5+2")).toBe(-3);
    expect(evaluate("10/4")).toBe(2.5);
    expect(evaluate("25 x 4 + 10")).toBe(110);
    expect(evaluate("sqrt(16)+1")).toBe(5);
    expect(evaluate("50%*200")).toBe(100);
    expect(evaluate("3,5*2")).toBe(7);
    expect(evaluate("12% dari 350000")).toBe(42000);
    expect(evaluate("15% of 80")).toBe(12);
    expect(looksLikeMath("12% dari 350000")).toBe(true);
  });
  it("menolak ekspresi rusak", () => {
    expect(evaluate("2+")).toBeNull();
    expect(evaluate("(2+3")).toBeNull();
    expect(evaluate("1/0")).toBeNull();
    expect(evaluate("halo")).toBeNull();
  });
  it("membaca angka gaya Indonesia dan Inggris", () => {
    expect(parseNumber("1.000.000")).toBe(1_000_000);
    expect(parseNumber("1.000.000,5")).toBe(1_000_000.5);
    expect(parseNumber("1,000,000.5")).toBe(1_000_000.5);
    expect(parseNumber("3.14")).toBe(3.14);
    expect(parseNumber("2,5")).toBe(2.5);
  });
  it("mengenali soal hitungan tanpa salah tangkap kalimat", () => {
    expect(looksLikeMath("25*4+10")).toBe(true);
    expect(looksLikeMath("12 x 3 =")).toBe(true);
    expect(looksLikeMath("2026")).toBe(false);
    expect(looksLikeMath("apa ibu kota jepang?")).toBe(false);
    expect(looksLikeMath("resep nasi goreng 2 porsi")).toBe(false);
  });
  it("format angka Indonesia", () => {
    expect(formatNumber(1234567.5)).toBe("1.234.567,5");
  });
});

describe("kurs", () => {
  it("mengenali berbagai pola", () => {
    expect(parseCurrency("100usd to idr =")).toEqual({ amount: 100, from: "USD", to: "IDR" });
    expect(parseCurrency("50 EUR ke IDR")).toEqual({ amount: 50, from: "EUR", to: "IDR" });
    expect(parseCurrency("rp 1.000.000 to usd")).toEqual({ amount: 1_000_000, from: "IDR", to: "USD" });
    expect(parseCurrency("10 dolar ke rupiah")).toEqual({ amount: 10, from: "USD", to: "IDR" });
    expect(parseCurrency("halo apa kabar")).toBeNull();
  });
});

describe("lirik", () => {
  const lrc = "[ar:X]\n[00:01.00]Baris satu\n[00:05.50]Baris dua\n[00:09.123][00:20.00]Baris tiga\n";
  it("membaca LRC termasuk stempel ganda", () => {
    const l = parseLrc(lrc);
    expect(l.map((x) => x.t)).toEqual([1000, 5500, 9123, 20000]);
    expect(l[2].text).toBe("Baris tiga");
  });
  it("memilih baris aktif", () => {
    const l = parseLrc(lrc);
    expect(activeLine(l, 0)).toBe(-1);
    expect(activeLine(l, 1000)).toBe(0);
    expect(activeLine(l, 7000)).toBe(1);
    expect(activeLine(l, 99_000)).toBe(3);
  });
  it("membersihkan judul YouTube", () => {
    expect(cleanTrack("Tulus - Hati-Hati di Jalan (Official Music Video)", "TULUS")).toEqual({
      title: "Hati-Hati di Jalan",
      artist: "Tulus",
    });
    expect(cleanTrack("Sial [Lirik]", "Mahalini - Topic")).toEqual({ title: "Sial", artist: "Mahalini" });
  });
});

describe("markdown aman", () => {
  it("meng-escape HTML berbahaya", () => {
    const html = renderMarkdown("<img src=x onerror=alert(1)> **tebal**");
    expect(html).not.toContain("<img");
    expect(html).toContain("<strong>tebal</strong>");
  });
  it("membuat daftar", () => {
    expect(renderMarkdown("- a\n- b")).toBe("<ul><li>a</li><li>b</li></ul>");
  });
  it("tidak membuat tautan non-http", () => {
    expect(renderMarkdown("[x](javascript:alert(1))")).not.toContain("<a");
  });
});

describe("pengaturan", () => {
  it("memperbaiki nilai rusak", () => {
    const s = normalize({ theme: "neon", waterGoal: 999, focusMin: -3, place: { lat: "x" } });
    expect(s.theme).toBe("macos");
    expect(s.waterGoal).toBe(20);
    expect(s.focusMin).toBe(1);
    expect(s.place).toEqual(DEFAULT_SETTINGS.place);
  });
  it("bawaan memakai gaya macOS", () => {
    expect(normalize(null).theme).toBe("macos");
  });
});

describe("cuaca", () => {
  it("menerjemahkan kode simbol", () => {
    expect(weatherDescribe("clearsky_day")).toEqual({ label: "Cerah", icon: "sun" });
    expect(weatherDescribe("partlycloudy_night").icon).toBe("cloud-moon");
    expect(weatherDescribe("heavyrainandthunder").label).toBe("Badai petir");
    expect(weatherDescribe("lightrain").label).toBe("Gerimis");
  });
});

describe("kalender iCal", () => {
  const ics = [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    "BEGIN:VEVENT",
    "UID:a",
    "DTSTART:20261210T020000Z",
    "DTEND:20261210T030000Z",
    "SUMMARY:Rapat tim",
    "END:VEVENT",
    "BEGIN:VEVENT",
    "UID:b",
    "DTSTART;VALUE=DATE:20261201",
    "DTEND;VALUE=DATE:20261202",
    "RRULE:FREQ=WEEKLY;COUNT=5",
    "SUMMARY:Olahraga",
    "END:VEVENT",
    "BEGIN:VEVENT",
    "UID:c",
    "DTSTART:20261215T010000Z",
    "DTEND:20261215T020000Z",
    "STATUS:CANCELLED",
    "SUMMARY:Batal",
    "END:VEVENT",
    "END:VCALENDAR",
  ].join("\r\n");

  it("membaca acara biasa, berulang, dan melewati yang dibatalkan", () => {
    const ev = parseIcs(ics, new Date(2026, 11, 1), new Date(2026, 11, 31, 23, 59));
    expect(ev.filter((e) => e.title === "Rapat tim")).toHaveLength(1);
    expect(ev.filter((e) => e.title === "Olahraga")).toHaveLength(5);
    expect(ev.some((e) => e.title === "Batal")).toBe(false);
  });

  it("acara sepanjang hari hanya muncul di harinya", () => {
    const ev = parseIcs(ics, new Date(2026, 11, 1), new Date(2026, 11, 7));
    const g = groupByDay(ev.filter((e) => e.title === "Olahraga"));
    expect(g.has(dayKey(new Date(2026, 11, 1)))).toBe(true);
    expect(g.has(dayKey(new Date(2026, 11, 2)))).toBe(false);
  });
});

describe("tema poni", () => {
  it("bawaan memakai mata", () => {
    expect(normalize({}).mascot).toBe("eyes");
  });
  it("pengguna lama yang mematikan mata mendapat poni polos", () => {
    expect(normalize({ eyes: false }).mascot).toBe("none");
  });
  it("pilihan tersimpan dipertahankan, nilai rusak kembali ke bawaan", () => {
    expect(normalize({ eyes: false, mascot: "cat" }).mascot).toBe("cat");
    expect(normalize({ mascot: "naga" }).mascot).toBe("eyes");
  });
});
