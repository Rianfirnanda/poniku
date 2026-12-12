// Pembaruan otomatis. Versi baru selalu dipasang sendiri, tanpa bertanya, saat poni sedang tidak dipakai.
import { getVersion } from "@tauri-apps/api/app";
import { tr } from "../lib/i18n.svelte";
import { invoke, loadJson, openUrl, saveJson } from "../lib/api";
import { RELEASES, type UpdateInfo } from "../lib/release";
import { showToast, store } from "./state.svelte";
import { rec } from "./recording.svelte";
import { askState } from "./panels/askState.svelte";

const FIRST_CHECK = 15_000;
// Tiap menit: satu berkas kecil (latest.json, kurang dari 1 KB) dari GitHub.
const EVERY = 60_000;

let pending: UpdateInfo | null = null;
let announced = "";
let installing = false;

/** Memulai ulang sekarang akan memutus sesuatu yang sedang dipakai. */
function busy() {
  return (
    store.open ||
    rec.active ||
    askState.busy ||
    store.draggingOut ||
    store.timer.running ||
    store.pomo.running ||
    store.stopwatch.running ||
    !!store.toast
  );
}

async function install(version: string) {
  if (installing) return;
  installing = true;
  showToast(
    { icon: "download", title: tr("Memperbarui Cilukba"), body: tr("Versi {v} dipasang. Poni muncul lagi sebentar.", { v: version }), tone: "accent" },
    60_000,
  );
  try {
    // Beri waktu membaca kabarnya sebelum poni hilang.
    await new Promise((r) => setTimeout(r, 3000));
    await invoke("update_install");
  } catch (e) {
    if (String(e) !== "NONE") showToast({ icon: "alert", title: tr("Pembaruan gagal"), body: tr("Dicoba lagi nanti."), tone: "orange" }, 6000);
  } finally {
    installing = false;
  }
}

function tryPending() {
  if (!pending || busy()) return;
  const { version } = pending;
  pending = null;
  install(version);
}

async function check() {
  if (installing) return;
  const info = await invoke<UpdateInfo | null>("update_check").catch(() => null);
  pending = null;
  if (!info) return;
  if (info.installable) {
    pending = info;
    tryPending();
    return;
  }
  // Versi tanpa instal tidak bisa memasang sendiri: cukup beri tahu sekali.
  if (announced === info.version) return;
  announced = info.version;
  showToast(
    {
      icon: "download",
      app: tr("Pembaruan"),
      title: tr("Cilukba {v} sudah ada", { v: info.version }),
      body: tr("Unduh versi barunya dari GitHub."),
      actions: [
        { label: tr("Unduh"), primary: true, run: () => void openUrl(RELEASES).catch(() => {}) },
        { label: tr("Nanti"), run: () => {} },
      ],
    },
    30_000,
  );
}

/** Setelah dimulai ulang dengan versi baru, katakan bahwa pembaruannya berhasil. */
async function announceUpdated() {
  const now = await getVersion().catch(() => "");
  if (!now) return;
  const seen = await loadJson<{ v: string }>("version");
  if (seen?.v === now) return;
  await saveJson("version", { v: now }).catch(() => {});
  if (seen) showToast({ icon: "check", title: tr("Cilukba sudah diperbarui"), body: tr("Sekarang versi {v}", { v: now }), tone: "green" }, 6000);
}

export function initUpdates() {
  announceUpdated();
  const first = setTimeout(check, FIRST_CHECK);
  const every = setInterval(check, EVERY);
  const waiting = setInterval(tryPending, 15_000);
  return () => {
    clearTimeout(first);
    clearInterval(every);
    clearInterval(waiting);
  };
}
