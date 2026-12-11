import { locale, tr } from "./i18n.svelte";

const dtfCache = new Map<string, Intl.DateTimeFormat>();
/** Pemformat tanggal yang dipakai ulang: membuat `Intl.DateTimeFormat` baru itu mahal di CPU yang lambat. */
export function dtf(opts: Intl.DateTimeFormatOptions) {
  const loc = locale();
  const key = loc + JSON.stringify(opts);
  let f = dtfCache.get(key);
  if (!f) dtfCache.set(key, (f = new Intl.DateTimeFormat(loc, opts)));
  return f;
}

export function mmss(ms: number) {
  const s = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = String(s % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${r}` : `${m}:${r}`;
}

export function clock(d = new Date()) {
  return dtf({ hour: "2-digit", minute: "2-digit", hour12: false }).format(d);
}

/** Kapan sesuatu terjadi: "15.00", "besok 09.00", atau "Min 13 09.00". */
export function whenLabel(at: number, now = new Date()) {
  const d = new Date(at);
  const midnight = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const days = Math.round((midnight(d) - midnight(now)) / 86_400_000);
  if (days === 0) return clock(d);
  if (days === 1) return `${tr("besok")} ${clock(d)}`;
  return `${dtf({ weekday: "short", day: "numeric" }).format(d)} ${clock(d)}`;
}

export function longDate(d = new Date()) {
  return dtf({ weekday: "long", day: "numeric", month: "long" }).format(d);
}

export function todayKey(d = new Date()) {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

export function fileName(path: string) {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

export function fileExt(path: string) {
  const n = fileName(path);
  const i = n.lastIndexOf(".");
  return i > 0 ? n.slice(i + 1).toLowerCase() : "";
}

/** Ukuran berkas yang mudah dibaca: 820 KB, 12,4 MB. */
export function fileSize(bytes: number) {
  const units = ["B", "KB", "MB", "GB"];
  let v = Math.max(0, bytes);
  let i = 0;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return `${new Intl.NumberFormat(locale(), { maximumFractionDigits: v < 100 && i > 0 ? 1 : 0 }).format(v)} ${units[i]}`;
}
