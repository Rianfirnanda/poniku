import { tr } from "../lib/i18n.svelte";
import { invoke } from "../lib/api";
import { store, showToast } from "./state.svelte";

export async function startOcr() {
  if (store.ocrBusy) return;
  store.ocrBusy = true;
  store.pinned = false;
  store.keyboard = false;
  store.open = false;
  try {
    const text = await invoke<string>("ocr_capture");
    store.ocrText = text;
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
