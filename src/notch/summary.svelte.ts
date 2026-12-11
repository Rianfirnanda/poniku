// Merangkum rekaman dengan AI, otomatis setelah selesai atau saat diminta.
import { tr } from "../lib/i18n.svelte";
import { invoke } from "../lib/api";
import { summarize, toError, AiError } from "../lib/gemini";
import { fromText, toText, MIN_CHARS, type Summary } from "../lib/summary";
import { addTodo, showToast, store } from "./state.svelte";
import { rec } from "./recording.svelte";

export const summary = $state<{ path: string; busy: boolean; data: Summary | null; error: string; added: boolean }>({
  path: "",
  busy: false,
  data: null,
  error: "",
  added: false,
});

function show() {
  store.panel = "record";
  store.open = true;
}

export function closeSummary() {
  Object.assign(summary, { path: "", data: null, error: "", added: false });
}

export function addTasks() {
  if (!summary.data || summary.added) return;
  // Dibalik supaya urutannya di daftar sama dengan di rangkuman.
  for (const task of [...summary.data.tasks].reverse()) addTodo(task.slice(0, 200));
  summary.added = true;
  showToast({ icon: "check", title: tr("Ditambahkan ke tugas"), body: tr("{n} tugas", { n: summary.data.tasks.length }), tone: "green" }, 2200);
}

async function make(path: string, text: string) {
  Object.assign(summary, { path, busy: true, data: null, error: "", added: false });
  try {
    const data = await summarize(text, $state.snapshot(store.settings) as typeof store.settings);
    await invoke("rec_save_summary", { path, text: toText(data, store.settings.language === "en") }).catch(() => {});
    summary.data = data;
    rec.saved++;
    return true;
  } catch (e) {
    summary.error = (e instanceof AiError ? e : toError(e)).message;
    return false;
  } finally {
    summary.busy = false;
  }
}

/** Dipanggil saat teks sebuah rekaman selesai ditulis. */
export async function summarizeWhenDone(path: string) {
  if (!store.settings.recSummary || summary.busy) return;
  const text = await invoke<string>("rec_text", { path }).catch(() => "");
  if (text.trim().length < MIN_CHARS) return;
  if (!(await make(path, text))) return;
  if (store.open && store.panel === "record") return;
  const tasks = summary.data?.tasks.length ?? 0;
  showToast(
    {
      icon: "check",
      app: tr("Rangkuman rekaman"),
      title: summary.data?.points[0] ?? summary.data?.tasks[0] ?? "",
      body: tasks ? tr("{n} tugas ditemukan", { n: tasks }) : "",
      actions: [
        { label: tr("Lihat"), primary: true, run: show },
        ...(tasks ? [{ label: tr("Tambah ke tugas"), run: addTasks }] : []),
      ],
    },
    20_000,
  );
}

/** Tombol Rangkum di daftar rekaman: buka yang sudah ada, atau buat baru. */
export async function openSummary(path: string, saved: boolean) {
  if (summary.busy) return;
  if (saved) {
    const text = await invoke<string>("rec_summary", { path }).catch(() => "");
    if (text) {
      Object.assign(summary, { path, data: fromText(text), error: "", added: false });
      return;
    }
  }
  const transcript = await invoke<string>("rec_text", { path }).catch(() => "");
  if (!transcript.trim()) {
    Object.assign(summary, { path, data: null, error: tr("Rekaman ini belum punya teks.") });
    return;
  }
  await make(path, transcript);
}
