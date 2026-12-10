import { loadIcs, parseIcs, type CalEvent } from "../../lib/calendar";
import { store } from "../state.svelte";

class CalState {
  events = $state<CalEvent[]>([]);
  loading = $state(false);
  error = $state("");
  key = $state("");
}

export const calState = new CalState();

/** Muat acara iCal di sekitar bulan `view` (dipakai halaman Kalender dan Widget). */
export async function loadCalendar(view: Date, force = false) {
  const url = store.settings.icalUrl.trim();
  if (!url) {
    calState.events = [];
    calState.error = "";
    calState.key = "";
    return;
  }
  const from = new Date(view.getFullYear(), view.getMonth() - 1, 20);
  const to = new Date(view.getFullYear(), view.getMonth() + 1, 12);
  const key = `${url}|${from.getTime()}`;
  if (!force && calState.key === key) return;
  calState.loading = true;
  calState.error = "";
  try {
    const text = await loadIcs(url, force);
    calState.events = parseIcs(text, from, to);
    calState.key = key;
  } catch (e) {
    calState.error = e instanceof Error ? e.message : String(e);
  } finally {
    calState.loading = false;
  }
}
