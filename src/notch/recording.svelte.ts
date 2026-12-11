// Keadaan perekam suara. Rekaman berjalan di Rust, jadi tetap lanjut walaupun poni ditutup.
import { tr } from "../lib/i18n.svelte";
import { invoke, listen } from "../lib/api";
import { mmss } from "../lib/format";
import { react, showToast, store } from "./state.svelte";
import { closeSummary, summarizeWhenDone } from "./summary.svelte";

interface RecInfo {
  path: string;
  source: string;
  transcribe: boolean;
  paused: boolean;
  seconds: number;
  noKey: boolean;
}

class Recording {
  active = $state(false);
  starting = $state(false);
  paused = $state(false);
  seconds = $state(0);
  level = $state(0);
  path = $state("");
  withText = $state(false);
  /** Kalimat yang sudah menjadi teks. */
  lines = $state<string[]>([]);
  /** Sedang mengubah suara menjadi teks. */
  writing = $state(false);
  problem = $state("");
  noKey = $state(false);
  /** Bertambah setiap ada rekaman selesai, supaya daftar dimuat ulang. */
  saved = $state(0);
}

export const rec = new Recording();

export function recError(code: string): string {
  switch (code) {
    case "NO_MIC":
      return tr("Mikrofon tidak ditemukan.");
    case "MIC_DENIED":
      return tr("Windows belum mengizinkan aplikasi memakai mikrofon.");
    case "NO_SPEAKER":
      return tr("Perangkat suara tidak ditemukan.");
    case "NO_KEY":
      return tr("Teks otomatis butuh kunci Gemini.");
    case "KEY_INVALID":
      return tr("Kunci Gemini tidak berlaku.");
    case "RATE_LIMIT":
      return tr("Batas gratis Gemini tercapai. Coba lagi sebentar.");
    case "BUSY":
      return tr("Perekam sedang dipakai.");
    default:
      return code;
  }
}

export async function startRecording() {
  if (rec.active || rec.starting) return;
  rec.starting = true;
  rec.problem = "";
  try {
    const info = await invoke<RecInfo>("rec_start", {
      source: store.settings.recSource,
      transcribe: store.settings.recTranscribe,
      language: store.settings.recLanguage,
    });
    rec.path = info.path;
    rec.withText = info.transcribe;
    rec.noKey = info.noKey;
    rec.lines = [];
    closeSummary();
    rec.writing = false;
    rec.paused = false;
    rec.seconds = 0;
    rec.level = 0;
    rec.active = true;
    react("happy", 1200);
  } catch (e) {
    rec.problem = recError(String(e));
    showToast({ icon: "alert", title: tr("Gagal merekam"), body: rec.problem, tone: "red" });
  } finally {
    rec.starting = false;
  }
}

export async function stopRecording() {
  if (!rec.active) return;
  rec.active = false;
  rec.level = 0;
  rec.paused = false;
  try {
    const done = await invoke<{ path: string; seconds: number }>("rec_stop");
    rec.seconds = done.seconds;
    if (!store.open || store.panel !== "record") {
      showToast({ icon: "check", title: tr("Rekaman disimpan"), body: mmss(done.seconds * 1000), tone: "green" }, 3000);
    }
  } catch {
    /* sudah berhenti */
  }
  rec.saved++;
}

export function toggleRecording() {
  return rec.active ? stopRecording() : startRecording();
}

export async function togglePause() {
  rec.paused = !rec.paused;
  if (rec.paused) rec.level = 0;
  await invoke("rec_pause", { paused: rec.paused }).catch(() => {});
}

export async function initRecording() {
  const offs = [
    await listen<{ level: number; seconds: number }>("rec-level", (e) => {
      if (!rec.active) return;
      rec.level = rec.paused ? 0 : e.payload.level;
      rec.seconds = e.payload.seconds;
    }),
    await listen<{ path: string; text: string }>("rec-text", (e) => {
      if (e.payload.path !== rec.path) return;
      rec.lines = [...rec.lines, e.payload.text];
      rec.problem = "";
    }),
    await listen<boolean>("rec-busy", (e) => (rec.writing = e.payload)),
    await listen<string>("rec-text-done", (e) => void summarizeWhenDone(e.payload)),
    await listen<string>("rec-error", (e) => (rec.problem = recError(e.payload))),
    await listen<string>("rec-failed", async (e) => {
      const message = recError(e.payload);
      await stopRecording();
      rec.problem = message;
      showToast({ icon: "alert", title: tr("Rekaman terhenti"), body: message, tone: "red" }, 6000);
    }),
  ];
  // Tampilan dimuat ulang saat rekaman masih berjalan.
  const s = await invoke<RecInfo | null>("rec_status").catch(() => null);
  if (s) {
    rec.path = s.path;
    rec.withText = s.transcribe;
    rec.paused = s.paused;
    rec.seconds = s.seconds;
    rec.active = true;
  }
  return () => offs.forEach((f) => f());
}
