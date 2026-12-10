// Halaman-halaman di poni, urut seperti titik penanda di bawah.
import type { Panel } from "./state.svelte";

export interface PageDef {
  id: Panel;
  /** Judul kecil di kiri kepala poni. Kosong untuk Musik. */
  title: string;
  /** Lebar poni saat halaman ini terbuka. */
  w: number;
}

export const PAGES: PageDef[] = [
  { id: "music", title: "", w: 400 },
  { id: "widgets", title: "Widget", w: 430 },
  { id: "today", title: "Hari ini", w: 560 },
  { id: "calendar", title: "Kalender", w: 500 },
  { id: "prayer", title: "Sholat", w: 520 },
  { id: "tools", title: "Alat", w: 480 },
  { id: "ask", title: "Tanya", w: 500 },
];

/** Lebar halaman Musik saat lirik ditampilkan di sampingnya. */
export const MUSIC_LYRICS_W = 560;

export const pageIndex = (id: Panel) => PAGES.findIndex((p) => p.id === id);

export function neighbor(id: Panel, dir: 1 | -1): Panel {
  const i = pageIndex(id);
  const n = (i + dir + PAGES.length) % PAGES.length;
  return PAGES[n].id;
}
