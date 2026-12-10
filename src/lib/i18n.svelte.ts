// Terjemahan tampilan. Teks Indonesia dipakai langsung sebagai kunci, jadi kode tetap mudah dibaca
// dan teks yang belum diterjemahkan tetap tampil dalam Bahasa Indonesia.
import { EN } from "./en";

export type Lang = "id" | "en";

export const i18n = $state({ lang: "id" as Lang });

/** Terjemahkan teks. Tanda {nama} diganti dengan nilai di vars. */
export function tr(id: string, vars?: Record<string, string | number>): string {
  let s = i18n.lang === "en" ? (EN[id] ?? id) : id;
  if (vars) for (const k in vars) s = s.split(`{${k}}`).join(String(vars[k]));
  return s;
}

/** Kode lokal untuk format tanggal, jam, dan angka. */
export function locale(): string {
  return i18n.lang === "en" ? "en-US" : "id-ID";
}

export function setLang(l: Lang) {
  i18n.lang = l === "en" ? "en" : "id";
  if (typeof document !== "undefined") document.documentElement.lang = i18n.lang;
}
