// Mode tampilan: gelap, terang, atau mengikuti Windows.
import { FONTS, type Appearance, type FontId } from "./settings";

const mq = typeof window !== "undefined" ? window.matchMedia("(prefers-color-scheme: dark)") : null;
export const system = $state({ dark: mq?.matches ?? true });
mq?.addEventListener("change", (e) => (system.dark = e.matches));

/** Pasang jenis huruf pilihan ke seluruh jendela. */
export function applyFont(id: FontId) {
  document.documentElement.style.setProperty("--font", (FONTS[id] ?? FONTS.inter).stack);
}

export function isLight(a: Appearance) {
  return a === "light" || (a === "system" && !system.dark);
}
