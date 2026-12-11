// Tombol cepat: aplikasi ("app:<id>"), situs, atau file/folder.
import { fileName } from "./format";

export interface Shortcut {
  id: string;
  name: string;
  target: string;
}

export const MAX_SHORTCUTS = 20;

export type ShortcutKind = "app" | "web" | "file";

export const kindOf = (target: string): ShortcutKind =>
  target.startsWith("app:") ? "app" : /^https?:\/\//i.test(target) ? "web" : "file";

/** "youtube.com" menjadi alamat lengkap. Kosong bila yang diketik bukan alamat. */
export function asUrl(input: string): string | null {
  const t = input.trim();
  if (/\s/.test(t)) return null;
  if (/^https?:\/\/[^/]+/i.test(t)) return t;
  return /^(?:[a-z0-9-]+\.)+[a-z]{2,}(?::\d+)?(?:[/?#].*)?$/i.test(t) ? `https://${t}` : null;
}

export function siteName(url: string) {
  const host = url.replace(/^https?:\/\//i, "").split(/[/?#]/)[0].replace(/^www\./i, "");
  const first = host.split(".")[0] || host;
  return first.charAt(0).toUpperCase() + first.slice(1);
}

/** Nama tombol untuk file atau folder: nama berkasnya tanpa akhiran pintasan. */
export const pathName = (path: string) => fileName(path).replace(/\.(lnk|exe|url)$/i, "");

/** Tambah di akhir, lewati yang sudah ada. */
export function withShortcuts(list: Shortcut[], more: Omit<Shortcut, "id">[]): Shortcut[] {
  const fresh = more.filter((m, i) => !list.some((s) => s.target === m.target) && more.findIndex((x) => x.target === m.target) === i);
  return [...list, ...fresh.map((m) => ({ ...m, id: crypto.randomUUID() }))].slice(0, MAX_SHORTCUTS);
}

/** Aplikasi yang namanya cocok; yang diawali kata itu didahulukan. */
export function searchApps<T extends { name: string }>(apps: T[], query: string, limit = 6): T[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  const starts = apps.filter((a) => a.name.toLowerCase().startsWith(q));
  const rest = apps.filter((a) => !a.name.toLowerCase().startsWith(q) && a.name.toLowerCase().includes(q));
  return [...starts, ...rest].slice(0, limit);
}
