// Mode tampilan: gelap, terang, atau mengikuti Windows.
import { FONTS, type Appearance, type FontId } from "./settings";

const mq = typeof window !== "undefined" ? window.matchMedia("(prefers-color-scheme: dark)") : null;
export const system = $state({ dark: mq?.matches ?? true });
mq?.addEventListener("change", (e) => (system.dark = e.matches));

/** Fitur huruf khusus: varian Inter, dan angka sejajar untuk Georgia (bawaannya naik-turun). */
const FEATURES: Partial<Record<FontId, string>> = { inter: '"cv11", "ss01", "ss03"', serif: '"lnum"' };

/** Pasang jenis huruf pilihan ke seluruh jendela. */
export function applyFont(id: FontId) {
  const root = document.documentElement.style;
  root.setProperty("--font", (FONTS[id] ?? FONTS.inter).stack);
  root.setProperty("--font-features", FEATURES[id in FONTS ? id : "inter"] ?? "normal");
}

export function isLight(a: Appearance) {
  return a === "light" || (a === "system" && !system.dark);
}
