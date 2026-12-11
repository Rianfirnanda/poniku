// Keadaan internet untuk poni kecil, halaman Sistem, dan kabar putus/tersambung.
import { tr } from "../lib/i18n.svelte";
import { listen } from "../lib/api";
import { netStep, newWatch } from "../lib/netlogic";
import { chime } from "../lib/sound";
import { showToast, store } from "./state.svelte";

export const NET_HISTORY = 36;

export const net = $state<{ known: boolean; offline: boolean; ms: number | null; history: (number | null)[] }>({
  known: false,
  offline: false,
  ms: null,
  history: [],
});

let watch = newWatch();

function span(seconds: number) {
  return seconds < 90 ? tr("{n} detik", { n: seconds }) : tr("{m} menit", { m: Math.round(seconds / 60) });
}

export function netSample(ms: number | null) {
  if (!store.settings.netAlerts) return;
  const { watch: next, event } = netStep(watch, ms, Date.now());
  watch = next;
  net.known = true;
  net.offline = next.offline;
  net.ms = ms;
  net.history = [...net.history, ms].slice(-NET_HISTORY);
  if (!event) return;
  if (event.type === "down") {
    if (store.settings.chime) chime("soft");
    showToast({ icon: "wifioff", title: tr("Internet terputus"), body: tr("Saya kabari kalau sudah tersambung lagi."), tone: "red" }, 6000);
  } else if (event.type === "up") {
    showToast({ icon: "wifi", title: tr("Internet tersambung lagi"), body: tr("Sempat putus {span}.", { span: span(event.seconds) }), tone: "green" }, 5000);
  } else {
    showToast({ icon: "wifi", title: tr("Internet sedang lambat"), body: tr("Respons sekitar {n} ms.", { n: event.ms }), tone: "orange" }, 5000);
  }
}

/** Pemantauan dimatikan di Pengaturan: lupakan keadaan lama. */
export function netReset() {
  watch = newWatch();
  Object.assign(net, { known: false, offline: false, ms: null, history: [] });
}

export const initNet = () => listen<number | null>("net-sample", (e) => netSample(e.payload));
