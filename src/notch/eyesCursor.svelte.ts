// Posisi kursor untuk mata yang melirik. Satu putaran baca saja, dibagi ke semua mata yang tampil.
import { invoke } from "../lib/api";

class EyesCursor {
  x = $state(-1);
  y = $state(-1);
  /** Waktu terakhir kursor bergerak (ms). */
  movedAt = $state(0);
}

export const eyesCursor = new EyesCursor();

let users = 0;
let timer: ReturnType<typeof setInterval> | undefined;

async function poll() {
  if (document.hidden) return;
  const p = await invoke<{ x: number; y: number } | null>("cursor_pos").catch(() => null);
  if (!p) return;
  if (Math.abs(p.x - eyesCursor.x) > 1 || Math.abs(p.y - eyesCursor.y) > 1) {
    eyesCursor.x = p.x;
    eyesCursor.y = p.y;
    eyesCursor.movedAt = Date.now();
  }
}

/** Mulai membaca kursor; kembalikan fungsi untuk berhenti. */
export function watchCursor() {
  users++;
  if (!timer) {
    poll();
    timer = setInterval(poll, 70);
  }
  return () => {
    users--;
    if (users <= 0) {
      users = 0;
      clearInterval(timer);
      timer = undefined;
    }
  };
}
