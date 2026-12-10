import { locale, tr } from "./i18n.svelte";
// Perhitungan waktu sholat berdasarkan posisi matahari (algoritma PrayTimes).

export interface Method {
  label: string;
  fajr: number;
  isha: number;
  ishaMinutes?: number;
  defaultAdjust: number;
}

export const METHODS: Record<string, Method> = {
  kemenag: { label: "Kemenag RI (Indonesia)", fajr: 20, isha: 18, defaultAdjust: 2 },
  jakim: { label: "JAKIM (Malaysia)", fajr: 20, isha: 18, defaultAdjust: 2 },
  muis: { label: "MUIS (Singapura)", fajr: 20, isha: 18, defaultAdjust: 2 },
  mwl: { label: "Muslim World League", fajr: 18, isha: 17, defaultAdjust: 0 },
  isna: { label: "ISNA (Amerika Utara)", fajr: 15, isha: 15, defaultAdjust: 0 },
  egypt: { label: "Otoritas Survei Mesir", fajr: 19.5, isha: 17.5, defaultAdjust: 0 },
  makkah: { label: "Umm al-Qura (Makkah)", fajr: 18.5, isha: 0, ishaMinutes: 90, defaultAdjust: 0 },
  karachi: { label: "Universitas Karachi", fajr: 18, isha: 18, defaultAdjust: 0 },
  turkey: { label: "Diyanet (Turki)", fajr: 18, isha: 17, defaultAdjust: 0 },
};

export type PrayerKey = "imsak" | "fajr" | "sunrise" | "dhuhr" | "asr" | "maghrib" | "isha";

export const PRAYER_NAMES: Record<PrayerKey, string> = {
  imsak: "Imsak",
  fajr: "Subuh",
  sunrise: "Terbit",
  dhuhr: "Dzuhur",
  asr: "Ashar",
  maghrib: "Maghrib",
  isha: "Isya",
};

export const OBLIGATORY: PrayerKey[] = ["fajr", "dhuhr", "asr", "maghrib", "isha"];

const rad = (d: number) => (d * Math.PI) / 180;
const deg = (r: number) => (r * 180) / Math.PI;
const sin = (d: number) => Math.sin(rad(d));
const cos = (d: number) => Math.cos(rad(d));
const tan = (d: number) => Math.tan(rad(d));
const arcsin = (x: number) => deg(Math.asin(x));
const arccos = (x: number) => deg(Math.acos(x));
const arctan2 = (y: number, x: number) => deg(Math.atan2(y, x));
const arccot = (x: number) => deg(Math.atan(1 / x));
const fix = (a: number, b: number) => {
  a = a - b * Math.floor(a / b);
  return a < 0 ? a + b : a;
};
const fixAngle = (a: number) => fix(a, 360);
const fixHour = (a: number) => fix(a, 24);

function julian(y: number, m: number, d: number) {
  if (m <= 2) {
    y -= 1;
    m += 12;
  }
  const A = Math.floor(y / 100);
  const B = 2 - A + Math.floor(A / 4);
  return Math.floor(365.25 * (y + 4716)) + Math.floor(30.6001 * (m + 1)) + d + B - 1524.5;
}

function sunPosition(jd: number) {
  const D = jd - 2451545.0;
  const g = fixAngle(357.529 + 0.98560028 * D);
  const q = fixAngle(280.459 + 0.98564736 * D);
  const L = fixAngle(q + 1.915 * sin(g) + 0.02 * sin(2 * g));
  const e = 23.439 - 0.00000036 * D;
  const RA = arctan2(cos(e) * sin(L), cos(L)) / 15;
  const eqt = q / 15 - fixHour(RA);
  const decl = arcsin(sin(e) * sin(L));
  return { decl, eqt };
}

export interface DayTimes {
  /** Waktu dalam milidetik Unix untuk setiap waktu sholat (NaN jika tidak terdefinisi). */
  imsak: number;
  fajr: number;
  sunrise: number;
  dhuhr: number;
  asr: number;
  maghrib: number;
  isha: number;
}

/**
 * Hitung waktu sholat untuk tanggal kalender lokal (y, m, d) di koordinat tertentu.
 * Hasilnya instan waktu absolut (ms Unix), sehingga aman ditampilkan di zona waktu mana pun.
 */
export function computeTimes(
  y: number,
  m: number,
  d: number,
  lat: number,
  lon: number,
  methodKey: string,
  adjustMin: number,
): DayTimes {
  const method = METHODS[methodKey] ?? METHODS.kemenag;
  const jDate = julian(y, m, d) - lon / (15 * 24);

  const midDay = (t: number) => fixHour(12 - sunPosition(jDate + t).eqt);
  const sunAngleTime = (angle: number, t: number, ccw = false) => {
    const decl = sunPosition(jDate + t).decl;
    const noon = midDay(t);
    const tt = (1 / 15) * arccos((-sin(angle) - sin(decl) * sin(lat)) / (cos(decl) * cos(lat)));
    return noon + (ccw ? -tt : tt);
  };
  const asrTime = (factor: number, t: number) => {
    const decl = sunPosition(jDate + t).decl;
    const angle = -arccot(factor + tan(Math.abs(lat - decl)));
    return sunAngleTime(angle, t);
  };

  const p = (h: number) => h / 24;
  let fajr = sunAngleTime(method.fajr, p(5), true);
  let sunrise = sunAngleTime(0.833, p(6), true);
  let dhuhr = midDay(p(12));
  let asr = asrTime(1, p(13));
  let sunset = sunAngleTime(0.833, p(18));
  let isha = method.ishaMinutes ? sunset + method.ishaMinutes / 60 : sunAngleTime(method.isha, p(18));

  // Satu iterasi lagi dengan tebakan dari hasil pertama agar lebih presisi.
  fajr = sunAngleTime(method.fajr, p(fajr), true);
  sunrise = sunAngleTime(0.833, p(sunrise), true);
  dhuhr = midDay(p(dhuhr));
  asr = asrTime(1, p(asr));
  sunset = sunAngleTime(0.833, p(sunset));
  isha = method.ishaMinutes ? sunset + method.ishaMinutes / 60 : sunAngleTime(method.isha, p(isha));

  const shift = -lon / 15;
  const base = Date.UTC(y, m - 1, d);
  const toMs = (h: number, adj: number, round: (x: number) => number = Math.ceil) => {
    if (!Number.isFinite(h)) return NaN;
    const ms = base + (h + shift) * 3600_000 + adj * 60_000;
    // Jadwal resmi membulatkan ke atas (terbit: ke bawah) ke menit penuh.
    return round(ms / 60_000) * 60_000;
  };
  const fajrMs = toMs(fajr, adjustMin);
  return {
    imsak: Number.isFinite(fajrMs) ? fajrMs - 10 * 60_000 : NaN,
    fajr: fajrMs,
    sunrise: toMs(sunrise, -adjustMin, Math.floor),
    dhuhr: toMs(dhuhr, adjustMin),
    asr: toMs(asr, adjustMin),
    maghrib: toMs(sunset, adjustMin),
    isha: toMs(isha, adjustMin),
  };
}

/** Tanggal kalender (y, m, d) saat ini di zona waktu tertentu. */
export function dateInZone(tz: string, at = new Date()): [number, number, number] {
  try {
    const parts = new Intl.DateTimeFormat("en-CA", {
      timeZone: tz,
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
    }).formatToParts(at);
    const get = (t: string) => Number(parts.find((p) => p.type === t)?.value);
    return [get("year"), get("month"), get("day")];
  } catch {
    return [at.getFullYear(), at.getMonth() + 1, at.getDate()];
  }
}

export function addDays([y, m, d]: [number, number, number], n: number): [number, number, number] {
  const t = new Date(Date.UTC(y, m - 1, d + n));
  return [t.getUTCFullYear(), t.getUTCMonth() + 1, t.getUTCDate()];
}

export interface NextPrayer {
  key: PrayerKey;
  at: number;
  current: PrayerKey | null;
}

export function nextPrayer(
  now: number,
  today: DayTimes,
  tomorrow: DayTimes,
): NextPrayer {
  let current: PrayerKey | null = null;
  for (const k of OBLIGATORY) {
    if (today[k] <= now) current = k;
  }
  for (const k of OBLIGATORY) {
    if (today[k] > now) return { key: k, at: today[k], current };
  }
  return { key: "fajr", at: tomorrow.fajr, current: "isha" };
}

export function formatClock(ms: number, tz: string) {
  if (!Number.isFinite(ms)) return "--.--";
  try {
    return new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit", hour12: false, timeZone: tz }).format(ms);
  } catch {
    return new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit", hour12: false }).format(ms);
  }
}

export function formatCountdown(ms: number) {
  const total = Math.max(0, Math.round(ms / 60_000));
  const h = Math.floor(total / 60);
  const m = total % 60;
  if (h === 0) return tr("{m} menit lagi", { m });
  if (m === 0) return tr("{h} jam lagi", { h });
  return tr("{h} jam {m} menit lagi", { h, m });
}
