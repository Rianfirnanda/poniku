// Posisi kursor untuk mata yang melirik. Satu putaran baca saja, dibagi ke semua mata yang tampil.
import { invoke } from "../lib/api";

class EyesCursor {
  x = $state(-1);
  y = $state(-1);
  /** Waktu terakhir kursor bergerak (ms). */
  movedAt = $state(0);
}

export const eyesCursor = new EyesCursor();

/** Selama kursor baru bergerak dibaca rapat, selain itu santai saja. */
const FAST_MS = 70;
const LAZY_MS = 220;
const ACTIVE_FOR = 3_000;

let users = 0;
let timer: ReturnType<typeof setTimeout> | undefined;

async function poll() {
  timer = undefined;
  if (users <= 0) return;
  if (!document.hidden) {
    const p = await invoke<{ x: number; y: number } | null>("cursor_pos").catch(() => null);
    if (p && (Math.abs(p.x - eyesCursor.x) > 1 || Math.abs(p.y - eyesCursor.y) > 1)) {
      eyesCursor.x = p.x;
      eyesCursor.y = p.y;
      eyesCursor.movedAt = Date.now();
    }
  }
  // Pembacaan tadi bisa selesai setelah mata terakhir berhenti memantau.
  if (users <= 0 || timer) return;
  timer = setTimeout(poll, Date.now() - eyesCursor.movedAt < ACTIVE_FOR ? FAST_MS : LAZY_MS);
}

/** Mulai membaca kursor; kembalikan fungsi untuk berhenti. Tanpa pemantau, tidak ada bacaan sama sekali. */
export function watchCursor() {
  users++;
  if (!timer) {
    timer = setTimeout(poll, 0);
  }
  let done = false;
  return () => {
    if (done) return;
    done = true;
    users = Math.max(0, users - 1);
    if (users === 0 && timer) {
      clearTimeout(timer);
      timer = undefined;
    }
  };
}
