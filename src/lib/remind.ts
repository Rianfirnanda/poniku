// Memahami kalimat pengingat: "jam 3 kirim laporan", "10 menit lagi angkat jemuran",
// "besok jam 9 pagi rapat", "remind me in 2 hours to call mom".

export interface Reminder {
  /** Waktu mengingatkan, dalam milidetik. */
  at: number;
  /** Isi pengingat tanpa keterangan waktunya. */
  text: string;
}

const PERIOD = "pagi|siang|sore|petang|malam|a\\.?m\\.?|p\\.?m\\.?|morning|afternoon|evening|night";

const RELATIVE = [
  // "10 menit lagi", "setengah jam lagi", "sejam lagi", "dalam 2 jam"
  /\b(?:dalam\s+)?(\d+(?:[.,]\d+)?\s*|setengah\s+|se)(detik|menit|mnt|jam|hari)\s+(?:lagi|kemudian)\b/i,
  /\bdalam\s+(\d+(?:[.,]\d+)?\s*|setengah\s+|se)(detik|menit|mnt|jam|hari)\b/i,
  // "in 10 minutes", "in an hour", "in half an hour"
  /\bin\s+(\d+(?:[.,]\d+)?\s*|half\s+an?\s+|an?\s+)(seconds?|secs?|minutes?|mins?|hours?|hrs?|days?)\b/i,
];

const CLOCK = [
  // "jam 3", "pukul 15.30", "jam setengah 4 sore", "at 3:15pm"
  new RegExp(`\\b(?:jam|pukul|pkl\\.?|at)\\s*(setengah\\s+)?(\\d{1,2})(?:[.:](\\d{2}))?(?![\\d])(?:\\s*(${PERIOD})(?![a-z]))?`, "i"),
  // "15:30 rapat"
  new RegExp(`\\b()(\\d{1,2}):(\\d{2})(?![\\d])(?:\\s*(${PERIOD})(?![a-z]))?`, "i"),
  // "3pm call"
  /\b()(\d{1,2})()\s*(a\.?m\.?|p\.?m\.?)(?![a-z])/i,
  // "15.30 rapat" hanya di awal kalimat, supaya angka seperti "versi 1.20" tidak ikut.
  new RegExp(`^()(\\d{1,2})\\.(\\d{2})(?![\\d])(?:\\s*(${PERIOD})(?![a-z]))?`, "i"),
];

const DAY = new RegExp(`\\b(hari ini|nanti|besok|lusa|today|tonight|tomorrow)\\b(?:\\s+(${PERIOD})(?![a-z]))?`, "i");
const PREFIX = /^\s*(?:(?:tolong\s+)?(?:ingatkan|ingetin)(?:\s+(?:saya|aku|gue|gw))?|(?:please\s+)?remind(?:\s+me)?)\b[\s,:]*/i;

/** Teks yang jelas-jelas diminta jadi pengingat. */
export const asksReminder = (input: string) => PREFIX.test(input);

function unitMs(unit: string) {
  const u = unit.toLowerCase();
  if (u === "detik" || u.startsWith("sec")) return 1000;
  if (u === "menit" || u === "mnt" || u.startsWith("min")) return 60_000;
  if (u === "jam" || u.startsWith("h")) return 3_600_000;
  return 86_400_000;
}

function amount(raw: string) {
  const r = raw.trim().toLowerCase();
  if (r === "setengah" || r.startsWith("half")) return 0.5;
  if (r === "se" || r === "a" || r === "an") return 1;
  return Number(r.replace(",", "."));
}

/** Jam 24 yang mungkin dimaksud. Tanpa keterangan pagi/malam, jam 1–12 punya dua arti. */
function hours(h: number, period: string): number[] {
  const p = period.toLowerCase().replace(/\./g, "");
  if (p === "am" || p === "pagi" || p === "morning") return [h % 12];
  if (p === "pm") return [(h % 12) + 12];
  if (p === "siang") return [h <= 5 ? h + 12 : h];
  if (p === "sore" || p === "petang" || p === "afternoon" || p === "evening") return [h < 12 ? h + 12 : h];
  if (p === "malam" || p === "night") return [h === 12 ? 0 : h <= 4 ? h : h < 12 ? h + 12 : h];
  if (h === 0 || h > 12) return [h];
  return h === 12 ? [12, 0] : [h, h + 12];
}

function resolve(h: number, m: number, period: string, dayOffset: number | null, now: Date): number {
  const options = hours(h, period);
  const days = dayOffset === null ? [0, 1] : [dayOffset, dayOffset + 1];
  for (const d of days) {
    const upcoming = options
      .map((hh) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + d, hh, m).getTime())
      .filter((t) => t > now.getTime())
      .sort((a, b) => a - b);
    // Antara dua arti, pilih yang jatuh pada jam orang biasanya bangun.
    const awake = upcoming.find((t) => {
      const hh = new Date(t).getHours();
      return hh >= 6 && hh <= 21;
    });
    if (awake !== undefined) return awake;
    if (upcoming.length && (options.length === 1 || dayOffset !== null)) return upcoming[0];
  }
  return new Date(now.getFullYear(), now.getMonth(), now.getDate() + days[1], options[0], m).getTime();
}

function tidy(text: string) {
  return text
    .replace(PREFIX, "")
    .replace(/\s+/g, " ")
    .replace(/^[\s,.:;-]+|[\s,.:;-]+$/g, "")
    .replace(/^(?:untuk|buat|to|that)\s+/i, "")
    .replace(/\s+(?:pada|nanti|on)$/i, "")
    .trim();
}

const cut = (s: string, m: RegExpMatchArray) => `${s.slice(0, m.index)} ${s.slice(m.index! + m[0].length)}`;

/** Kosong bila kalimatnya tidak menyebut waktu. */
export function parseReminder(input: string, now = new Date()): Reminder | null {
  const source = input.trim().replace(PREFIX, "");
  for (const re of RELATIVE) {
    const m = source.match(re);
    if (!m) continue;
    const ms = amount(m[1]) * unitMs(m[2]);
    if (!(ms > 0) || ms > 366 * 86_400_000) return null;
    return { at: now.getTime() + Math.round(ms), text: tidy(cut(source, m)) };
  }
  for (const re of CLOCK) {
    const m = source.match(re);
    if (!m) continue;
    let h = Number(m[2]);
    let min = Number(m[3] || 0);
    if (h > 23 || min > 59) return null;
    if (m[1]) {
      // "setengah 4" berarti 3.30.
      h = h === 1 ? 12 : h - 1;
      min = 30;
    }
    let rest = cut(source, m);
    const day = rest.match(DAY);
    let offset: number | null = null;
    let period = m[4] ?? "";
    if (day) {
      const word = day[1].toLowerCase();
      offset = word === "besok" || word === "tomorrow" ? 1 : word === "lusa" ? 2 : word === "nanti" ? null : 0;
      period ||= day[2] ?? (word === "tonight" ? "night" : "");
      rest = cut(rest, day);
    }
    return { at: resolve(h, min, period, offset, now), text: tidy(rest) };
  }
  return null;
}
