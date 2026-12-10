// Suasana hati tokoh di poni, dibagi oleh mata dan semua maskot supaya reaksinya seragam.
import { store } from "./state.svelte";
import { askState } from "./panels/askState.svelte";
import { eyesCursor } from "./eyesCursor.svelte";

/** Reaksi singkat yang dipicu kejadian (klik, galat, baterai, dan sebagainya). */
export type ReactKind = "surprised" | "happy" | "wink" | "love" | "angry" | "dizzy" | "confused" | "sad";
export type Mood = ReactKind | "think" | "focus" | "vibe" | "sleepy" | "bored" | "idle";

/** Batas baterai yang membuat tokoh sedih. */
export const LOW_BATTERY = 20;
/** Lama tanpa gerakan kursor sebelum tokoh bosan (ms). */
const BORED_AFTER = 4 * 60_000;

/** Baca suasana saat ini. Aman dipakai di dalam $derived karena hanya membaca state reaktif. */
export function currentMood(): Mood {
  if (store.react) return store.react.kind;
  if (askState.busy) return "think";
  if (store.pomo.running || store.timer.running || store.stopwatch.running) return "focus";
  if (store.media?.present && store.media.playing) return "vibe";
  const b = store.battery;
  if (b && !b.charging && b.percent !== null && b.percent <= LOW_BATTERY) return "sad";
  const hour = new Date(store.now).getHours();
  if (hour >= 23 || hour < 5) return "sleepy";
  if (eyesCursor.movedAt > 0 && store.now - eyesCursor.movedAt > BORED_AFTER) return "bored";
  return "idle";
}

const POKES = ["happy", "wink", "love", "surprised"] as const;
let pokes: number[] = [];

/** Ekspresi berikutnya saat tokoh diklik. Klik bertubi-tubi membuatnya kesal, lalu pusing. */
export function nextPoke(): ReactKind {
  const now = Date.now();
  pokes = [...pokes.filter((t) => now - t < 3000), now];
  if (pokes.length >= 9) {
    pokes = [];
    return "dizzy";
  }
  if (pokes.length >= 5) return "angry";
  const cur = store.react?.kind;
  const i = cur ? (POKES.indexOf(cur as (typeof POKES)[number]) + 1) % POKES.length : 0;
  return POKES[i];
}
