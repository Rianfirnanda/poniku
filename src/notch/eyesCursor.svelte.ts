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
const FAST_MS = 100;
const LAZY_MS = 250;
const ACTIVE_FOR = 3_000;
/** Pupil hanya bergeser sekitar 2 piksel; geseran kursor sekecil ini tidak terlihat di mata. */
const DEAD_PX = 4;
/** Waktu gerak terakhir diperbarui paling sering sekali per jeda ini. */
const TOUCH_MS = 250;

let users = 0;
let timer: ReturnType<typeof setTimeout> | undefined;

/** Terima posisi kursor baru; true bila cukup jauh dari yang tersimpan sehingga mata perlu tahu. */
export function noteCursor(p: { x: number; y: number }, now = Date.now()) {
  if (Math.abs(p.x - eyesCursor.x) <= DEAD_PX && Math.abs(p.y - eyesCursor.y) <= DEAD_PX) return false;
  eyesCursor.x = p.x;
  eyesCursor.y = p.y;
  if (now - eyesCursor.movedAt > TOUCH_MS) eyesCursor.movedAt = now;
  return true;
}

async function poll() {
  timer = undefined;
  if (users <= 0) return;
  if (!document.hidden) {
    const p = await invoke<{ x: number; y: number } | null>("cursor_pos").catch(() => null);
    if (p) noteCursor(p);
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
