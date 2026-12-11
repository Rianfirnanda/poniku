import { tick } from "svelte";
import { tr } from "../lib/i18n.svelte";
import { invoke } from "../lib/api";
import { store, showToast } from "./state.svelte";
import { askState } from "./panels/askState.svelte";

/** Pilih area layar, lalu salin teksnya atau langsung terjemahkan. */
export async function startOcr(then: "copy" | "translate" = "copy") {
  if (store.ocrBusy) return;
  store.ocrBusy = true;
  store.pinned = false;
  store.keyboard = false;
  store.open = false;
  try {
    const text = await invoke<string>("ocr_capture");
    store.ocrText = text;
    if (then === "translate") return await showTranslation(text);
    const preview = text.replace(/\s+/g, " ").slice(0, 70);
    showToast({ icon: "scan", title: tr("Teks tersalin"), body: preview, tone: "green" }, 3600);
  } catch (e) {
    const msg = String(e);
    if (msg === "CANCELLED" || msg === "BUSY") return;
    if (msg === "EMPTY") showToast({ icon: "alert", title: tr("Tidak ada teks terbaca"), body: tr("Coba pilih area yang lebih jelas."), tone: "orange" });
    else showToast({ icon: "alert", title: tr("Gagal membaca teks"), body: msg, tone: "red" });
  } finally {
    store.ocrBusy = false;
  }
}

async function showTranslation(text: string) {
  askState.mode = "translate";
  askState.text = text;
  askState.result = null;
  askState.error = null;
  askState.autoTranslate = true;
  store.panel = "ask";
  store.open = true;
  store.keyboard = true;
  await invoke("focus_notch").catch(() => {});
  await tick();
  window.dispatchEvent(new CustomEvent("cilukba:focus-ask"));
}

export function cancelOcr() {
  invoke("ocr_cancel").catch(() => {});
}

export async function copyWithToast(text: string, title = tr("Disalin")) {
  try {
    await invoke("copy_text", { text });
    showToast({ icon: "copy", title, body: text.replace(/\s+/g, " ").slice(0, 70), tone: "accent" }, 1800);
  } catch (e) {
    showToast({ icon: "alert", title: tr("Gagal menyalin"), body: String(e), tone: "red" });
  }
}
