import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export { invoke, listen };
export type { UnlistenFn };

export interface HttpText {
  status: number;
  body: string;
}

export async function fetchText(url: string): Promise<HttpText> {
  return invoke<HttpText>("fetch_text", { url });
}

export async function fetchJson<T = unknown>(url: string): Promise<T> {
  const r = await fetchText(url);
  if (r.status < 200 || r.status >= 300) throw new Error(`HTTP ${r.status}`);
  return JSON.parse(r.body) as T;
}

export const copyText = (text: string) => invoke<void>("copy_text", { text });
export const openUrl = (url: string) => invoke<void>("open_url", { url });
export const openSettings = (section?: string) => invoke<void>("open_settings", { section });

export interface HotkeyInfo {
  action: "ask" | "ocr" | "translate" | "mic" | "record";
  keys: string;
  ok: boolean;
}
export const hotkeyStatus = () => invoke<HotkeyInfo[]>("hotkey_status").catch(() => [] as HotkeyInfo[]);

/** Kombinasi tombol yang benar-benar aktif untuk sebuah aksi, atau "" bila gagal didaftarkan. */
export async function hotkeyLabel(action: HotkeyInfo["action"]) {
  const h = (await hotkeyStatus()).find((x) => x.action === action);
  return h?.ok ? h.keys : "";
}

export async function loadJson<T>(name: string): Promise<T | null> {
  try {
    return (await invoke<T | null>("load_json", { name })) ?? null;
  } catch {
    return null;
  }
}

export const saveJson = (name: string, value: unknown) => invoke<void>("save_json", { name, value });

/** Simpan dengan jeda agar penulisan beruntun tidak membebani disk. */
export function debouncedSaver(name: string, ms = 400) {
  let t: ReturnType<typeof setTimeout> | undefined;
  return (value: unknown) => {
    clearTimeout(t);
    t = setTimeout(() => {
      saveJson(name, $snapshot(value)).catch(() => {});
    }, ms);
  };
}

function $snapshot(v: unknown) {
  return JSON.parse(JSON.stringify(v));
}
