// Kapan internet dianggap putus, tersambung lagi, atau lambat.

export interface Watch {
  /** Pernah tersambung. Tanpa ini, jaringan yang memblokir pemeriksaan akan dikira putus. */
  seenOnline: boolean;
  offline: boolean;
  offlineAt: number;
  fails: number;
  goods: number;
  recent: number[];
  slowAt: number;
}

export type NetEvent = { type: "down" } | { type: "up"; seconds: number } | { type: "slow"; ms: number } | null;

export const SLOW_MS = 700;
const FAILS_TO_DOWN = 3;
const GOODS_TO_UP = 2;
const SAMPLES = 6;
const SLOW_AGAIN = 15 * 60_000;

export const newWatch = (): Watch => ({ seenOnline: false, offline: false, offlineAt: 0, fails: 0, goods: 0, recent: [], slowAt: 0 });

export function median(values: number[]) {
  const s = [...values].sort((a, b) => a - b);
  const mid = Math.floor(s.length / 2);
  return s.length % 2 ? s[mid] : Math.round((s[mid - 1] + s[mid]) / 2);
}

/** `ms` null berarti pemeriksaan gagal. */
export function netStep(prev: Watch, ms: number | null, now: number): { watch: Watch; event: NetEvent } {
  const w: Watch = { ...prev };
  let event: NetEvent = null;
  if (ms === null) {
    if (w.fails === 0 && !w.offline) w.offlineAt = now;
    w.fails++;
    w.goods = 0;
    if (!w.offline && w.seenOnline && w.fails >= FAILS_TO_DOWN) {
      w.offline = true;
      w.recent = [];
      event = { type: "down" };
    }
  } else {
    w.fails = 0;
    w.goods++;
    w.seenOnline = true;
    w.recent = [...w.recent, ms].slice(-SAMPLES);
    if (w.offline && w.goods >= GOODS_TO_UP) {
      w.offline = false;
      event = { type: "up", seconds: Math.round((now - w.offlineAt) / 1000) };
    } else if (!w.offline && w.recent.length >= SAMPLES && median(w.recent) > SLOW_MS && now - w.slowAt > SLOW_AGAIN) {
      w.slowAt = now;
      event = { type: "slow", ms: median(w.recent) };
    }
  }
  return { watch: w, event };
}
