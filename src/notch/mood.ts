// Suasana hati tokoh di poni, dibagi oleh mata dan semua maskot supaya reaksinya seragam.
import { store } from "./state.svelte";
import { askState } from "./panels/askState.svelte";

export type Mood = "surprised" | "happy" | "wink" | "love" | "think" | "focus" | "vibe" | "sleepy" | "idle";

/** Baca suasana saat ini. Aman dipakai di dalam $derived karena hanya membaca state reaktif. */
export function currentMood(): Mood {
  if (store.react) return store.react.kind;
  if (askState.busy) return "think";
  if (store.pomo.running || store.timer.running || store.stopwatch.running) return "focus";
  if (store.media?.present && store.media.playing) return "vibe";
  const hour = new Date(store.now).getHours();
  if (hour >= 23 || hour < 5) return "sleepy";
  return "idle";
}

const POKES = ["happy", "wink", "love", "surprised"] as const;

/** Ekspresi berikutnya saat tokoh diklik. */
export function nextPoke(): (typeof POKES)[number] {
  const cur = store.react?.kind;
  const i = cur ? (POKES.indexOf(cur) + 1) % POKES.length : 0;
  return POKES[i];
}
