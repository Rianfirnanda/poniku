import { tr } from "../lib/i18n.svelte";
import { addDays, computeTimes, dateInZone, nextPrayer, OBLIGATORY, PRAYER_NAMES, type DayTimes } from "../lib/prayer";
import { store, showToast } from "./state.svelte";
import { chime } from "../lib/sound";

let cacheKey = "";
let cached: { today: DayTimes; tomorrow: DayTimes } | null = null;

export function prayerDays(now = store.now) {
  const s = store.settings;
  const day = dateInZone(s.place.tz, new Date(now));
  const key = `${day.join("-")}|${s.place.lat}|${s.place.lon}|${s.prayerMethod}|${s.prayerAdjust}`;
  if (key !== cacheKey || !cached) {
    const tm = addDays(day, 1);
    cached = {
      today: computeTimes(day[0], day[1], day[2], s.place.lat, s.place.lon, s.prayerMethod, s.prayerAdjust),
      tomorrow: computeTimes(tm[0], tm[1], tm[2], s.place.lat, s.place.lon, s.prayerMethod, s.prayerAdjust),
    };
    cacheKey = key;
  }
  return cached;
}

export function prayerInfo(now = store.now) {
  const { today, tomorrow } = prayerDays(now);
  return { today, tomorrow, next: nextPrayer(now, today, tomorrow) };
}

let lastCheck = Date.now();

/** Dipanggil berkala: munculkan pengingat saat masuk waktu sholat. */
export function checkPrayerReminder() {
  const now = Date.now();
  const from = lastCheck;
  lastCheck = now;
  if (!store.settings.prayerReminder || now - from > 5 * 60_000) return;
  const { today } = prayerDays(now);
  for (const k of OBLIGATORY) {
    const t = today[k];
    if (Number.isFinite(t) && t > from && t <= now) {
      if (store.settings.chime) chime("soft");
      showToast({ icon: "moon", title: tr("Waktunya {name}", { name: tr(PRAYER_NAMES[k]) }), body: store.settings.place.name, tone: "accent" }, 12_000);
    }
  }
}
