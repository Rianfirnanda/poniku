import { describe, expect, it } from "vitest";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { EN } from "./en";
import { tr, setLang, locale } from "./i18n.svelte";
import { MASCOTS, EYE_STYLES, ACCENTS, LANGUAGES } from "./settings";
import { PRAYER_NAMES, METHODS } from "./prayer";
import { PAGES } from "../notch/pages";
import { SPECS } from "../notch/mascots/rig";

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    if (statSync(p).isDirectory()) return files(p);
    return /\.(svelte|ts)$/.test(n) && !/\.test\.ts$|en\.ts$/.test(n) ? [p] : [];
  });
}

describe("bahasa Inggris", () => {
  it("setiap teks yang dibungkus tr() punya terjemahan", () => {
    const missing = new Set<string>();
    for (const f of files("src")) {
      const src = readFileSync(f, "utf8");
      for (const m of src.matchAll(/\btr\(\s*"((?:[^"\\]|\\.)*)"/g)) {
        if (!(m[1] in EN)) missing.add(`${m[1]}  (${f})`);
      }
      // Kedua cabang ternary di dalam tr(a ? "x" : "y").
      for (const m of src.matchAll(/\btr\([^()"]*\?\s*"([^"]+)"\s*:\s*"([^"]+)"/g)) {
        for (const k of [m[1], m[2]]) if (!(k in EN)) missing.add(`${k}  (${f})`);
      }
    }
    expect([...missing]).toEqual([]);
  });

  it("label data juga punya terjemahan", () => {
    const keys = [
      ...MASCOTS.flatMap((m) => [m.label, m.sub]),
      ...EYE_STYLES.map((e) => e.label),
      ...Object.values(ACCENTS).map((a) => a.label),
      ...LANGUAGES.map((l) => l.label),
      ...Object.values(PRAYER_NAMES),
      ...Object.values(METHODS).map((m) => m.label),
      ...PAGES.map((p) => p.title),
      ...Object.values(SPECS).flatMap((s) => s.says),
    ];
    expect(keys.filter((k) => k && !(k in EN))).toEqual([]);
  });

  it("menerjemahkan dan mengisi nilai", () => {
    setLang("en");
    expect(tr("Waktunya {name}", { name: "Asr" })).toBe("Time for Asr");
    expect(locale()).toBe("en-US");
    expect(tr("teks tanpa terjemahan")).toBe("teks tanpa terjemahan");
    setLang("id");
    expect(tr("Waktunya {name}", { name: "Ashar" })).toBe("Waktunya Ashar");
    expect(locale()).toBe("id-ID");
  });
});
