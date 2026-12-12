import { tr } from "../lib/i18n.svelte";
import { LOW_BATTERY, type ReactKind } from "./mood";
import { invoke, listen, loadJson, saveJson } from "../lib/api";
import { DEFAULT_SETTINGS, MASCOTS, normalize, saveSettings, type Settings } from "../lib/settings";
import { cleanTrack, findLyrics, type Lyrics } from "../lib/lyrics";
import { extractPalette } from "../lib/color";
import { todayKey, whenLabel } from "../lib/format";
import { parseReminder } from "../lib/remind";
import type { Shortcut } from "../lib/shortcuts";
import { chime } from "../lib/sound";

export type Panel =
  | "music"
  | "control"
  | "launch"
  | "record"
  | "widgets"
  | "today"
  | "timer"
  | "notes"
  | "calendar"
  | "prayer"
  | "system"
  | "mirror"
  | "tools"
  | "ask";

export interface Note {
  id: string;
  text: string;
  color: string;
  updated: number;
}

export interface MediaInfo {
  present: boolean;
  key: string;
  title: string;
  artist: string;
  album: string;
  app: string;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  updatedMs: number;
  canNext: boolean;
  canPrev: boolean;
  canSeek: boolean;
}

export type ToastIcon =
  | "check"
  | "bell"
  | "timer"
  | "alert"
  | "scan"
  | "moon"
  | "coffee"
  | "copy"
  | "info"
  | "download"
  | "calendar"
  | "battery"
  | "plug"
  | "eye"
  | "wifi"
  | "wifioff";

export interface PopupAction {
  label: string;
  run: () => void;
  primary?: boolean;
}

export interface ToastData {
  id: number;
  icon: ToastIcon;
  title: string;
  body?: string;
  tone?: "accent" | "green" | "orange" | "red";
  /** Popup besar: nama pengirim, ikon aplikasi, dan tombol aksi. */
  app?: string;
  image?: string;
  actions?: PopupAction[];
}

export interface Osd {
  kind: "volume" | "brightness" | "mic";
  value: number;
  muted: boolean;
}

export interface Todo {
  id: string;
  text: string;
  done: boolean;
  day: string;
  /** Waktu pengingat, bila tugas ini punya. */
  at?: number;
  /** Pengingatnya sudah berbunyi. */
  rang?: boolean;
}

export interface ShelfItem {
  path: string;
  added: number;
}

class Store {
  settings = $state<Settings>({ ...DEFAULT_SETTINGS });
  panel = $state<Panel>("music");
  /** Lirik ditampilkan di samping pemutar (halaman Musik melebar). */
  lyricsSide = $state(true);
  battery = $state<{ percent: number | null; charging: boolean } | null>(null);
  open = $state(false);
  pinned = $state(false);
  hovered = $state(false);
  focused = $state(false);
  dragging = $state(false);
  /** File dari Shelf sedang diseret ke aplikasi lain. */
  draggingOut = $state(false);
  keyboard = $state(false);
  busy = $state(0);
  toast = $state<ToastData | null>(null);
  /** Indikator volume, kecerahan, atau mikrofon. */
  osd = $state<Osd | null>(null);
  micMuted = $state(false);
  /** Sedang menyeret penggeser: poni jangan menutup. */
  sliding = $state(false);
  /** Ada jendela (misalnya tab browser) tepat di bawah poni. */
  covered = $state(false);
  /** Mode hemat otomatis menyala: laptop sedang sibuk atau Penghemat Baterai aktif. */
  eco = $state(false);
  /** Intip lagu singkat saat lagu berganti. */
  peek = $state<{ key: string; title: string; artist: string; app: string } | null>(null);
  now = $state(Date.now());

  media = $state<MediaInfo | null>(null);
  thumb = $state("");
  thumbKey = $state("");
  lyrics = $state<Lyrics | null>(null);
  lyricsKey = $state("");
  lyricsStatus = $state<"idle" | "loading" | "none" | "ok">("idle");

  todos = $state<Todo[]>([]);
  water = $state<{ day: string; count: number }>({ day: todayKey(), count: 0 });
  shelf = $state<ShelfItem[]>([]);
  shortcuts = $state<Shortcut[]>([]);
  clips = $state<string[]>([]);
  ocrText = $state("");
  ocrBusy = $state(false);

  notes = $state<Note[]>([]);
  /** Hitung mundur bebas di halaman Timer. */
  timer = $state({ running: false, endsAt: 0, remaining: 5 * 60_000, total: 5 * 60_000 });
  stopwatch = $state<{ running: boolean; startedAt: number; acc: number; laps: number[] }>({
    running: false,
    startedAt: 0,
    acc: 0,
    laps: [],
  });
  /** Reaksi singkat mata (kaget, senang, dan lainnya). */
  react = $state<{ kind: ReactKind; at: number } | null>(null);

  pomo = $state<{ mode: "focus" | "break"; running: boolean; endsAt: number; remaining: number }>({
    mode: "focus",
    running: false,
    endsAt: 0,
    remaining: DEFAULT_SETTINGS.focusMin * 60_000,
  });

  /** Gerakan dikurangi: pilihan pengguna, atau mode hemat otomatis sedang menyala. */
  get calm() {
    return this.settings.reduceMotion || this.eco;
  }

  /** Posisi lagu saat ini, diperkirakan dari waktu pembaruan terakhir. */
  get positionMs() {
    const m = this.media;
    if (!m || !m.present) return 0;
    let p = m.positionMs + (m.playing ? Math.max(0, this.now - m.updatedMs) : 0);
    if (m.durationMs > 0) p = Math.min(p, m.durationMs);
    return Math.max(0, p);
  }

  /** Ada lirik untuk lagu yang sedang diputar. */
  get hasLyrics() {
    const m = this.media;
    if (!m?.present || this.lyricsStatus !== "ok" || !this.lyrics || this.lyricsKey !== m.key) return false;
    return this.lyrics.synced.length > 0 || this.lyrics.plain.length > 0;
  }

  get timerLeft() {
    return this.timer.running ? Math.max(0, this.timer.endsAt - this.now) : this.timer.remaining;
  }

  get stopwatchMs() {
    const w = this.stopwatch;
    return w.acc + (w.running ? Math.max(0, this.now - w.startedAt) : 0);
  }

  get pomoLeft() {
    return this.pomo.running ? Math.max(0, this.pomo.endsAt - this.now) : this.pomo.remaining;
  }

  /** Perlu detak rapat (4× per detik): ada hitung mundur berjalan, atau posisi lagu sedang terlihat. */
  get fastClock() {
    if (this.pomo.running || this.timer.running || this.stopwatch.running) return true;
    const m = this.media;
    if (!m?.present || !m.playing) return false;
    if (this.open && this.panel === "music") return true;
    const synced = this.lyrics?.synced.length && this.lyricsKey === m.key && this.lyricsStatus === "ok";
    return !!(this.settings.lyricsInNotch && synced);
  }
}

export const store = new Store();

let toastTimer: ReturnType<typeof setTimeout> | undefined;
let toastSeq = 0;

let reactTimer: ReturnType<typeof setTimeout> | undefined;

/** Mata menunjukkan ekspresi sebentar. */
export function react(kind: ReactKind, ms = 1600) {
  clearTimeout(reactTimer);
  store.react = { kind, at: Date.now() };
  reactTimer = setTimeout(() => (store.react = null), ms);
}

/** Popup besar (punya aksi atau pengirim). Selagi tampil, kabar lain menunggu giliran. */
export const isPopup = (t: ToastData | null) => !!t && !!(t.app || t.actions?.length);
let waiting: { toast: ToastData; ms: number }[] = [];
let toastLeft = 0;
let toastStarted = 0;

function present(toast: ToastData, ms: number) {
  clearTimeout(toastTimer);
  react(toast.tone === "red" || toast.tone === "orange" ? "surprised" : "happy");
  store.toast = toast;
  toastLeft = ms;
  toastStarted = Date.now();
  toastTimer = setTimeout(dismissToast, ms);
}

export function showToast(t: Omit<ToastData, "id">, ms = 4200) {
  const toast = { ...t, id: ++toastSeq };
  if (isPopup(store.toast)) {
    // Umpan balik singkat dilewati; popup lain dan pengingat antre.
    if (isPopup(toast) || ms >= 3000) waiting = [...waiting, { toast, ms }].slice(-5);
    return;
  }
  present(toast, ms);
}

/** Tahan popup selama kursor ada di atasnya. */
export function holdToast(hold: boolean) {
  if (!store.toast) return;
  clearTimeout(toastTimer);
  if (hold) {
    toastLeft = Math.max(1500, toastLeft - (Date.now() - toastStarted));
  } else {
    toastStarted = Date.now();
    toastTimer = setTimeout(dismissToast, toastLeft);
  }
}

let osdTimer: ReturnType<typeof setTimeout> | undefined;

export function showOsd(o: Osd) {
  // Saat poni terbuka, nilainya sudah terlihat di Panel Kontrol.
  if (!store.settings.osd || store.open) return;
  clearTimeout(osdTimer);
  store.osd = o;
  osdTimer = setTimeout(() => (store.osd = null), 1600);
}

let peekTimer: ReturnType<typeof setTimeout> | undefined;

export function showPeek(m: MediaInfo, ms = 3600) {
  const t = cleanTrack(m.title, m.artist);
  clearTimeout(peekTimer);
  store.peek = { key: m.key, title: t.title || m.title, artist: t.artist, app: m.app };
  react("happy", 1400);
  peekTimer = setTimeout(() => (store.peek = null), ms);
}

export function dismissToast() {
  clearTimeout(toastTimer);
  store.toast = null;
  const next = waiting.shift();
  if (next) setTimeout(() => (store.toast ? waiting.unshift(next) : present(next.toast, next.ms)), 260);
}

/* ---------- Data tersimpan ---------- */

function persist(name: string, value: unknown) {
  saveJson(name, JSON.parse(JSON.stringify(value))).catch(() => {});
}

export function saveTodos() {
  persist("todos", store.todos);
}
export function saveWater() {
  persist("water", store.water);
}
export function saveShelf() {
  persist("shelf", store.shelf);
}
export function saveShortcuts() {
  persist("shortcuts", store.shortcuts);
}
let notesTimer: ReturnType<typeof setTimeout> | undefined;
export function saveNotes() {
  clearTimeout(notesTimer);
  notesTimer = setTimeout(() => persist("notes", store.notes), 400);
}

export function addWater(delta: number) {
  const day = todayKey();
  if (store.water.day !== day) store.water = { day, count: 0 };
  store.water.count = Math.max(0, Math.min(30, store.water.count + delta));
  saveWater();
}

/* ---------- Tugas dan pengingat ---------- */

const SNOOZE_MS = 10 * 60_000;

/** Tambah tugas. Bila kalimatnya menyebut waktu, tugas itu sekaligus jadi pengingat. */
export function addTodo(input: string): Todo | null {
  const raw = input.trim();
  if (!raw) return null;
  const r = parseReminder(raw);
  const todo: Todo = { id: crypto.randomUUID(), text: r ? r.text || tr("Pengingat") : raw, done: false, day: todayKey(), ...(r ? { at: r.at } : {}) };
  store.todos = [todo, ...store.todos];
  saveTodos();
  return todo;
}

function updateTodo(id: string, patch: Partial<Todo>) {
  store.todos = store.todos.map((t) => (t.id === id ? { ...t, ...patch } : t));
  saveTodos();
}

function reminderTick() {
  const now = Date.now();
  const due = store.todos.find((t) => t.at && !t.rang && !t.done && t.at <= now);
  if (!due) return;
  updateTodo(due.id, { rang: true });
  if (store.settings.chime) chime("done");
  showToast(
    {
      icon: "bell",
      app: tr("Pengingat"),
      title: due.text,
      body: whenLabel(due.at!),
      actions: [
        { label: tr("Selesai"), primary: true, run: () => updateTodo(due.id, { done: true, day: todayKey() }) },
        { label: tr("Tunda 10 menit"), run: () => updateTodo(due.id, { at: Date.now() + SNOOZE_MS, rang: false }) },
      ],
    },
    60_000,
  );
}

/* ---------- Pomodoro ---------- */

export function pomoDuration(mode: "focus" | "break") {
  return (mode === "focus" ? store.settings.focusMin : store.settings.breakMin) * 60_000;
}

export function pomoToggle() {
  const p = store.pomo;
  if (p.running) {
    p.remaining = Math.max(0, p.endsAt - Date.now());
    p.running = false;
  } else {
    if (p.remaining <= 0) p.remaining = pomoDuration(p.mode);
    p.endsAt = Date.now() + p.remaining;
    p.running = true;
  }
}

export function pomoReset(mode = store.pomo.mode) {
  store.pomo = { mode, running: false, endsAt: 0, remaining: pomoDuration(mode) };
}

function pomoTick() {
  const p = store.pomo;
  if (!p.running || Date.now() < p.endsAt) return;
  const finished = p.mode;
  const next = finished === "focus" ? "break" : "focus";
  store.pomo = { mode: next, running: false, endsAt: 0, remaining: pomoDuration(next) };
  if (store.settings.chime) chime("done");
  showToast(
    finished === "focus"
      ? { icon: "coffee", title: tr("Sesi fokus selesai"), body: tr("Istirahat {n} menit dulu.", { n: store.settings.breakMin }), tone: "green" }
      : { icon: "timer", title: tr("Istirahat selesai"), body: tr("Siap mulai sesi fokus berikutnya."), tone: "accent" },
    7000,
  );
}

/* ---------- Timer & stopwatch ---------- */

/** Pasang durasi baru. Bila timer sedang berjalan, langsung mulai ulang dengan durasi itu. */
/** Ganti tokoh poni ke berikutnya dan simpan. */
export function cycleMascot() {
  const list = MASCOTS.map((m) => m.id);
  const next = list[(list.indexOf(store.settings.mascot) + 1) % list.length];
  store.settings = { ...store.settings, mascot: next, eyes: next === "eyes" };
  saveSettings($state.snapshot(store.settings) as Settings).catch(() => {});
  react("happy", 1200);
  return MASCOTS.find((m) => m.id === next)!;
}

export function timerSet(ms: number) {
  const v = Math.max(1000, Math.min(24 * 3_600_000, ms));
  const run = store.timer.running;
  store.timer = { running: run, endsAt: run ? Date.now() + v : 0, remaining: v, total: v };
}

/** Tambah atau kurangi waktu tanpa menghentikan timer. */
export function timerAdjust(deltaMs: number) {
  const t = store.timer;
  if (!t.running) return timerSet(t.remaining + deltaMs);
  const left = Math.max(1000, Math.min(24 * 3_600_000, t.endsAt - Date.now() + deltaMs));
  store.timer = { ...t, endsAt: Date.now() + left, total: Math.max(left, t.total + deltaMs) };
}

export function timerToggle() {
  const t = store.timer;
  if (t.running) {
    t.remaining = Math.max(0, t.endsAt - Date.now());
    t.running = false;
  } else {
    if (t.remaining <= 0) t.remaining = t.total;
    t.endsAt = Date.now() + t.remaining;
    t.running = true;
  }
}

export function timerReset() {
  store.timer = { running: false, endsAt: 0, remaining: store.timer.total, total: store.timer.total };
}

function timerTick() {
  const t = store.timer;
  if (!t.running || Date.now() < t.endsAt) return;
  store.timer = { running: false, endsAt: 0, remaining: 0, total: t.total };
  if (store.settings.chime) chime("done");
  showToast({ icon: "bell", title: tr("Waktu habis"), body: tr("Timer sudah selesai."), tone: "orange" }, 8000);
}

export function stopwatchToggle() {
  const w = store.stopwatch;
  if (w.running) {
    w.acc += Date.now() - w.startedAt;
    w.running = false;
  } else {
    w.startedAt = Date.now();
    w.running = true;
  }
}

export function stopwatchLap() {
  const w = store.stopwatch;
  if (w.running) w.laps = [w.acc + Math.max(0, Date.now() - w.startedAt), ...w.laps].slice(0, 50);
}

export function stopwatchReset() {
  store.stopwatch = { running: false, startedAt: 0, acc: 0, laps: [] };
}

/* ---------- Musik & lirik ---------- */

async function loadLyricsFor(m: MediaInfo) {
  const key = m.key;
  store.lyricsKey = key;
  store.lyrics = null;
  store.lyricsStatus = "loading";
  // Tunggu sebentar: beberapa pemutar memperbarui durasi setelah judul.
  await new Promise((r) => setTimeout(r, 600));
  if (store.lyricsKey !== key) return;
  const cur = store.media;
  const res = await findLyrics(m.title, m.artist, cur?.key === key ? cur.durationMs : m.durationMs);
  if (store.lyricsKey !== key) return;
  store.lyrics = res;
  store.lyricsStatus = res && (res.synced.length || res.plain.length) ? "ok" : "none";
}

function onMedia(m: MediaInfo) {
  const prevKey = store.media?.key;
  store.media = m;
  if (!m.present) {
    store.lyrics = null;
    store.lyricsKey = "";
    store.lyricsStatus = "idle";
    return;
  }
  if (m.key !== prevKey && m.key !== store.lyricsKey) {
    loadLyricsFor(m);
  }
  // Pembaruan pertama saat aplikasi baru menyala tidak perlu diintip.
  if (prevKey !== undefined && m.key !== prevKey && m.playing && m.title && !store.open) {
    showPeek(m);
  }
  if (m.key !== store.thumbKey) {
    store.thumb = "";
  }
}

function onThumb(t: { key: string; src: string }) {
  store.thumbKey = t.key;
  store.thumb = t.src;
  extractPalette(t.src).then((p) => {
    if (!p || store.thumbKey !== t.key) return;
    document.documentElement.style.setProperty("--art-1", p.primary);
    document.documentElement.style.setProperty("--art-2", p.secondary);
  });
}

export function retryLyrics() {
  if (store.media?.present) loadLyricsFor(store.media);
}

/* ---------- Baterai ---------- */

type BatteryState = { percent: number | null; charging: boolean };

function onBattery(prev: BatteryState, now: BatteryState) {
  if (now.percent === null || prev.percent === null) return;
  const alerts = store.settings.batteryAlerts;
  if (!prev.charging && now.charging) {
    // Senang saat charger dicolok.
    react("happy", 2200);
    if (alerts) showToast({ icon: "plug", title: tr("Charger tersambung"), body: tr("Baterai {n}%", { n: now.percent }), tone: "green" }, 2600);
    return;
  }
  if (now.charging) return;
  for (const limit of [10, LOW_BATTERY]) {
    if (prev.percent > limit && now.percent <= limit) {
      react("surprised", 2000);
      if (alerts)
        showToast({ icon: "battery", title: tr("Baterai tinggal {n}%", { n: now.percent }), body: tr("Sambungkan charger."), tone: limit === 10 ? "red" : "orange" }, 6000);
      return;
    }
  }
}

/* ---------- Inisialisasi ---------- */

export async function initStore() {
  store.settings = normalize(await loadJson("settings"));
  store.pomo.remaining = pomoDuration("focus");

  const todos = await loadJson<Todo[]>("todos");
  if (Array.isArray(todos)) {
    // Tugas selesai dari hari sebelumnya dibersihkan otomatis.
    const today = todayKey();
    store.todos = todos.filter((t) => !(t.done && t.day !== today));
  }
  const water = await loadJson<{ day: string; count: number }>("water");
  if (water && water.day === todayKey()) store.water = water;
  const notes = await loadJson<Note[]>("notes");
  if (Array.isArray(notes)) store.notes = notes.filter((n) => n && typeof n.text === "string");
  const shortcuts = await loadJson<Shortcut[]>("shortcuts");
  if (Array.isArray(shortcuts)) store.shortcuts = shortcuts.filter((s) => s && typeof s.target === "string");
  const shelf = await loadJson<ShelfItem[]>("shelf");
  if (Array.isArray(shelf)) {
    const exists = await invoke<boolean[]>("path_exists", { paths: shelf.map((s) => s.path) }).catch(() => shelf.map(() => true));
    store.shelf = shelf.filter((_, i) => exists[i]);
  }

  await listen<{ name: string; value: unknown }>("data-changed", (e) => {
    if (e.payload.name === "settings") {
      const prev = store.settings;
      store.settings = normalize(e.payload.value);
      if (!store.pomo.running && (prev.focusMin !== store.settings.focusMin || prev.breakMin !== store.settings.breakMin)) {
        pomoReset(store.pomo.mode);
      }
    }
  });
  await listen<MediaInfo>("media", (e) => onMedia(e.payload));
  await listen<{ key: string; src: string }>("media-thumb", (e) => onThumb(e.payload));
  await listen<string[]>("clip-history", (e) => (store.clips = e.payload));

  const readBattery = () =>
    invoke<{ percent: number | null; charging: boolean }>("battery")
      .then((b) => {
        const prev = store.battery;
        store.battery = b;
        if (prev) onBattery(prev, b);
      })
      .catch(() => {});
  readBattery();
  setInterval(readBattery, 5_000);

  await listen<Osd>("osd", (e) => {
    if (e.payload.kind === "mic") store.micMuted = e.payload.muted;
    showOsd(e.payload);
  });
  await listen<boolean>("mic-muted", (e) => (store.micMuted = e.payload));
  invoke<{ mic: { muted: boolean } | null }>("controls_state")
    .then((c) => (store.micMuted = !!c?.mic?.muted))
    .catch(() => {});

  const snap = await invoke<{ info: MediaInfo; thumb: { key: string; src: string } | null }>("media_state").catch(() => null);
  if (snap) {
    onMedia(snap.info);
    if (snap.thumb) onThumb(snap.thumb);
  }
  store.clips = await invoke<string[]>("clip_history").catch(() => []);

  startClock();
}

/**
 * Detak jam. Hanya berdetak rapat saat ada yang perlu mengalir (hitung mundur, lirik);
 * selain itu cukup sekali tiap detik, tepat di pergantian detik supaya jam tidak telat.
 */
function startClock() {
  $effect.root(() => {
    // Diturunkan dulu supaya pewaktu hanya diatur ulang saat rapat/tidaknya benar-benar berganti.
    const wantFast = $derived(store.fastClock);
    $effect(() => {
      const fast = wantFast;
      let t: ReturnType<typeof setTimeout>;
      const beat = () => {
        store.now = Date.now();
        pomoTick();
        timerTick();
        reminderTick();
        t = setTimeout(beat, fast ? 250 : 1005 - (Date.now() % 1000));
      };
      store.now = Date.now();
      t = setTimeout(beat, fast ? 250 : 1005 - (Date.now() % 1000));
      return () => clearTimeout(t);
    });
  });
}
