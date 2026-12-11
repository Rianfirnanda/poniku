// Halaman-halaman di poni, urut seperti titik penanda di bawah.
import type { Component } from "svelte";
import Music from "@lucide/svelte/icons/music";
import LayoutGrid from "@lucide/svelte/icons/layout-grid";
import ListChecks from "@lucide/svelte/icons/list-checks";
import Timer from "@lucide/svelte/icons/timer";
import StickyNote from "@lucide/svelte/icons/sticky-note";
import CalendarDays from "@lucide/svelte/icons/calendar-days";
import Moon from "@lucide/svelte/icons/moon";
import Gauge from "@lucide/svelte/icons/gauge";
import ScanFace from "@lucide/svelte/icons/scan-face";
import Wrench from "@lucide/svelte/icons/wrench";
import Sparkles from "@lucide/svelte/icons/sparkles";
import SlidersVertical from "@lucide/svelte/icons/sliders-vertical";
import Mic from "@lucide/svelte/icons/mic";
import Zap from "@lucide/svelte/icons/zap";
import type { Panel } from "./state.svelte";

export interface PageDef {
  id: Panel;
  /** Judul kecil di kiri kepala poni. Kosong untuk Musik. */
  title: string;
  /** Lebar poni saat halaman ini terbuka. */
  w: number;
  /** Warna khas halaman: dipakai untuk cahaya, ikon judul, dan titik aktif. */
  hue: string;
  icon: Component;
}

export const PAGES: PageDef[] = [
  { id: "music", title: "", w: 400, hue: "var(--art-1)", icon: Music },
  { id: "control", title: "Kontrol", w: 480, hue: "#64a8ff", icon: SlidersVertical },
  { id: "launch", title: "Tombol cepat", w: 440, hue: "#ff7ac6", icon: Zap },
  { id: "widgets", title: "Widget", w: 430, hue: "#3d8bff", icon: LayoutGrid },
  { id: "today", title: "Hari ini", w: 560, hue: "#ff9f0a", icon: ListChecks },
  { id: "timer", title: "Timer", w: 470, hue: "#ff5e57", icon: Timer },
  { id: "notes", title: "Catatan", w: 470, hue: "#ffd60a", icon: StickyNote },
  { id: "record", title: "Rekam", w: 480, hue: "#ff453a", icon: Mic },
  { id: "calendar", title: "Kalender", w: 500, hue: "#ff375f", icon: CalendarDays },
  { id: "prayer", title: "Sholat", w: 520, hue: "#30d158", icon: Moon },
  { id: "system", title: "Sistem", w: 470, hue: "#40c8e0", icon: Gauge },
  { id: "mirror", title: "Cermin", w: 400, hue: "#bf5af2", icon: ScanFace },
  { id: "tools", title: "Alat", w: 480, hue: "#7d7aff", icon: Wrench },
  { id: "ask", title: "Tanya", w: 500, hue: "#5b6cff", icon: Sparkles },
];

/** Lebar halaman Musik saat lirik ditampilkan di sampingnya. */
export const MUSIC_LYRICS_W = 560;

export const pageIndex = (id: Panel) => PAGES.findIndex((p) => p.id === id);
export const pageDef = (id: Panel) => PAGES[pageIndex(id)] ?? PAGES[0];

/** Halaman yang tampil (Musik dan Tanya selalu ada). */
export function visiblePages(hidden: string[]): PageDef[] {
  return PAGES.filter((p) => p.id === "music" || p.id === "ask" || !hidden.includes(p.id));
}

export function neighbor(id: Panel, dir: 1 | -1, hidden: string[] = []): Panel {
  const list = visiblePages(hidden);
  const i = Math.max(0, list.findIndex((p) => p.id === id));
  const n = (i + dir + list.length) % list.length;
  return list[n].id;
}
