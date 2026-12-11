import { describe, expect, it } from "vitest";
import { asksReminder, parseReminder } from "./remind";

// Jumat, 11 Desember 2026, pukul 12.30.
const now = new Date(2026, 11, 11, 12, 30);

function read(input: string, at = now) {
  const r = parseReminder(input, at);
  if (!r) return null;
  const d = new Date(r.at);
  return `${d.getDate()} ${String(d.getHours()).padStart(2, "0")}.${String(d.getMinutes()).padStart(2, "0")} ${r.text}`;
}

describe("pengingat bebas", () => {
  it("jam tanpa keterangan diambil yang paling dekat di jam bangun", () => {
    expect(read("jam 3 kirim laporan")).toBe("11 15.00 kirim laporan");
    expect(read("jam 9 telepon ibu")).toBe("11 21.00 telepon ibu");
    expect(read("jam 11 rapat")).toBe("12 11.00 rapat");
    expect(read("kirim laporan jam 15.45")).toBe("11 15.45 kirim laporan");
  });

  it("memahami pagi, siang, sore, malam, dan setengah", () => {
    expect(read("jam 7 pagi olahraga")).toBe("12 07.00 olahraga");
    expect(read("jam 8 malam minum obat")).toBe("11 20.00 minum obat");
    expect(read("jam 1 siang makan")).toBe("11 13.00 makan");
    expect(read("jam setengah 4 jemput adik")).toBe("11 15.30 jemput adik");
    expect(read("makan malam jam 7")).toBe("11 19.00 makan malam");
    expect(read("jam 12 malam tidur")).toBe("12 00.00 tidur");
  });

  it("memahami besok, lusa, dan nanti malam", () => {
    expect(read("besok jam 9 rapat tim")).toBe("12 09.00 rapat tim");
    expect(read("rapat tim besok pagi jam 8")).toBe("12 08.00 rapat tim");
    expect(read("lusa pukul 10 setor berkas")).toBe("13 10.00 setor berkas");
    expect(read("telepon ibu nanti malam jam 8")).toBe("11 20.00 telepon ibu");
  });

  it("memahami hitungan mundur", () => {
    expect(read("10 menit lagi angkat jemuran")).toBe("11 12.40 angkat jemuran");
    expect(read("setengah jam lagi cek oven")).toBe("11 13.00 cek oven");
    expect(read("istirahat 2 jam lagi")).toBe("11 14.30 istirahat");
    expect(read("sejam lagi")).toBe("11 13.30 ");
  });

  it("membuang kata ingatkan", () => {
    expect(read("ingatkan saya jam 4 untuk kirim email")).toBe("11 16.00 kirim email");
    expect(read("remind me in 15 minutes to stretch")).toBe("11 12.45 stretch");
    expect(read("call mom tomorrow at 9am")).toBe("12 09.00 call mom");
    expect(read("3pm standup")).toBe("11 15.00 standup");
    expect(asksReminder("Ingatkan aku besok")).toBe(true);
    expect(asksReminder("apa itu pengingat")).toBe(false);
  });

  it("tugas biasa tidak dianggap pengingat", () => {
    expect(read("beli telur 10 butir")).toBeNull();
    expect(read("rilis versi 1.20")).toBeNull();
    expect(read("besok kirim laporan")).toBeNull();
    expect(read("jam 40 salah")).toBeNull();
    expect(read("")).toBeNull();
  });
});
