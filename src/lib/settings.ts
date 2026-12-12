import { loadJson, saveJson } from "./api";

export type Theme = "macos" | "black" | "artwork";
export type FontId = "inter" | "segoe" | "rounded" | "grotesk" | "serif" | "mono";
export const FONTS: Record<FontId, { label: string; stack: string }> = {
  inter: { label: "Inter", stack: '"Inter Variable", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif' },
  segoe: { label: "Segoe UI", stack: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif' },
  rounded: { label: "Nunito", stack: '"Nunito Variable", "Segoe UI", system-ui, sans-serif' },
  grotesk: { label: "Space Grotesk", stack: '"Space Grotesk Variable", "Segoe UI", system-ui, sans-serif' },
  serif: { label: "Georgia", stack: 'Georgia, "Times New Roman", serif' },
  mono: { label: "Cascadia", stack: '"Cascadia Code", "Cascadia Mono", Consolas, monospace' },
};
export type EyeStyle = "pill" | "round" | "dot" | "anime" | "line";
export const EYE_STYLES: { id: EyeStyle; label: string }[] = [
  { id: "pill", label: "Kapsul" },
  { id: "round", label: "Bulat" },
  { id: "anime", label: "Anime" },
  { id: "dot", label: "Titik" },
  { id: "line", label: "Garis" },
];
export type Appearance = "dark" | "light" | "system";
export type AiProvider = "gemini" | "claude" | "codex";
export type Mascot = "eyes" | "spider" | "cat" | "bat" | "robot" | "ghost" | "none";

/** Tema poni: tokoh kecil yang hidup di poni. */
export const MASCOTS: { id: Mascot; label: string; sub: string }[] = [
  { id: "eyes", label: "Mata", sub: "Sepasang mata di dalam poni" },
  { id: "spider", label: "Laba-laba", sub: "Bergelantungan di benang" },
  { id: "cat", label: "Kucing", sub: "Berpegangan di tepi poni" },
  { id: "bat", label: "Kelelawar", sub: "Tidur terbalik, bangun saat disentuh" },
  { id: "robot", label: "Robot", sub: "Menggantung dengan satu tangan" },
  { id: "ghost", label: "Hantu", sub: "Mengintip dari balik poni" },
  { id: "none", label: "Polos", sub: "Tanpa tokoh" },
];
export type Accent = "blue" | "purple" | "pink" | "red" | "orange" | "yellow" | "green" | "graphite";

export interface Place {
  name: string;
  region: string;
  lat: number;
  lon: number;
  tz: string;
}

export interface Settings {
  theme: Theme;
  /** Mode terang atau gelap untuk poni dan jendela Pengaturan. */
  appearance: Appearance;
  /** Jenis huruf seluruh aplikasi. */
  font: FontId;
  /** Bentuk mata di poni. */
  eyeStyle: EyeStyle;
  /** Bahasa tampilan aplikasi. */
  language: "id" | "en";
  accent: Accent;
  hoverDelay: "fast" | "normal" | "slow";
  hideFullscreen: boolean;
  lyricsInNotch: boolean;
  clipboardHistory: boolean;
  reduceMotion: boolean;
  /** Mengalah otomatis: gerakan dikurangi saat laptop sibuk atau Penghemat Baterai menyala. */
  autoEco: boolean;
  aiModel: string;
  /** Sumber AI: Gemini (kunci API) atau langganan yang terpasang di laptop. */
  aiProvider: AiProvider;
  claudeModel: string;
  codexModel: string;
  aiLanguage: string;
  translateTarget: string;
  place: Place;
  prayerMethod: string;
  prayerAdjust: number;
  prayerReminder: boolean;
  chime: boolean;
  tempUnit: "c" | "f";
  icalUrl: string;
  waterGoal: number;
  focusMin: number;
  breakMin: number;
  /** Mata kecil yang hidup di poni (lama, kini diganti oleh mascot). */
  eyes: boolean;
  /** Tema poni: tokoh yang hidup di poni. */
  mascot: Mascot;
  /** Halaman yang disembunyikan dari poni. */
  hiddenPages: string[];
  /** Notifikasi Windows muncul dari poni. */
  winNotifications: boolean;
  /** Isi pesan notifikasi tidak ditampilkan. */
  hideNotificationText: boolean;
  /** Indikator saat volume, kecerahan, atau mikrofon diubah. */
  osd: boolean;
  downloadAlerts: boolean;
  meetingReminder: boolean;
  batteryAlerts: boolean;
  /** Pengingat istirahat mata tiap sekian menit; 0 = mati. */
  eyeRestMin: number;
  recSource: "mic" | "system" | "both";
  recTranscribe: boolean;
  recLanguage: "id" | "en" | "auto";
  /** Letak poni di tepi atas layar: 0 paling kiri, 0.5 tengah, 1 paling kanan. */
  notchPos: number;
  /** Poni menyingkir: saat ada jendela di bawahnya, selalu, atau tidak pernah. */
  autoHide: "covered" | "always" | "off";
  /** Beri kabar saat internet putus atau lambat. */
  netAlerts: boolean;
  /** Rangkum rekaman begitu selesai. */
  recSummary: boolean;
}

export const DEFAULT_SETTINGS: Settings = {
  theme: "macos",
  appearance: "dark",
  font: "inter",
  eyeStyle: "pill",
  language: "id",
  accent: "blue",
  hoverDelay: "normal",
  hideFullscreen: true,
  lyricsInNotch: true,
  clipboardHistory: true,
  reduceMotion: false,
  autoEco: true,
  aiModel: "gemini-flash-latest",
  aiProvider: "gemini",
  claudeModel: "",
  codexModel: "",
  aiLanguage: "Bahasa Indonesia",
  translateTarget: "id",
  place: { name: "Bengkulu", region: "Bengkulu, Indonesia", lat: -3.7928, lon: 102.2608, tz: "Asia/Jakarta" },
  prayerMethod: "kemenag",
  prayerAdjust: 2,
  prayerReminder: true,
  chime: true,
  tempUnit: "c",
  icalUrl: "",
  waterGoal: 8,
  focusMin: 25,
  breakMin: 5,
  eyes: true,
  mascot: "eyes",
  hiddenPages: [],
  winNotifications: true,
  hideNotificationText: false,
  osd: true,
  downloadAlerts: true,
  meetingReminder: true,
  batteryAlerts: true,
  eyeRestMin: 0,
  recSource: "mic",
  recTranscribe: true,
  recLanguage: "id",
  notchPos: 0.5,
  autoHide: "covered",
  netAlerts: true,
  recSummary: true,
};

export const ACCENTS: Record<Accent, { label: string; color: string }> = {
  blue: { label: "Biru", color: "#0a84ff" },
  purple: { label: "Ungu", color: "#bf5af2" },
  pink: { label: "Merah muda", color: "#ff375f" },
  red: { label: "Merah", color: "#ff453a" },
  orange: { label: "Oranye", color: "#ff9f0a" },
  yellow: { label: "Kuning", color: "#ffd60a" },
  green: { label: "Hijau", color: "#30d158" },
  graphite: { label: "Grafit", color: "#98989d" },
};

export const LANGUAGES: { code: string; label: string }[] = [
  { code: "id", label: "Indonesia" },
  { code: "en", label: "Inggris" },
  { code: "ja", label: "Jepang" },
  { code: "ko", label: "Korea" },
  { code: "zh", label: "Mandarin" },
  { code: "ar", label: "Arab" },
  { code: "ms", label: "Melayu" },
  { code: "jv", label: "Jawa" },
  { code: "su", label: "Sunda" },
  { code: "de", label: "Jerman" },
  { code: "fr", label: "Prancis" },
  { code: "es", label: "Spanyol" },
  { code: "nl", label: "Belanda" },
  { code: "pt", label: "Portugis" },
  { code: "ru", label: "Rusia" },
  { code: "th", label: "Thai" },
  { code: "vi", label: "Vietnam" },
  { code: "hi", label: "Hindi" },
  { code: "tr", label: "Turki" },
  { code: "it", label: "Italia" },
];

export function languageLabel(code: string) {
  return LANGUAGES.find((l) => l.code === code)?.label ?? code;
}

function clampNum(v: unknown, min: number, max: number, d: number) {
  const n = typeof v === "number" && Number.isFinite(v) ? v : d;
  return Math.min(max, Math.max(min, Math.round(n)));
}

/** Gabungkan data tersimpan dengan bawaan, sekaligus membuang nilai yang rusak. */
export function normalize(raw: unknown): Settings {
  const s = { ...DEFAULT_SETTINGS, ...(raw && typeof raw === "object" ? (raw as Partial<Settings>) : {}) };
  if (!["macos", "black", "artwork"].includes(s.theme)) s.theme = "macos";
  if (!["dark", "light", "system"].includes(s.appearance)) s.appearance = "dark";
  if (!(s.font in FONTS)) s.font = "inter";
  if (!EYE_STYLES.some((e) => e.id === s.eyeStyle)) s.eyeStyle = "pill";
  if (s.language !== "en") s.language = "id";
  if (!(s.accent in ACCENTS)) s.accent = "blue";
  if (!["fast", "normal", "slow"].includes(s.hoverDelay)) s.hoverDelay = "normal";
  const p = s.place as Partial<Place> | undefined;
  if (!p || typeof p.lat !== "number" || typeof p.lon !== "number" || !p.tz) s.place = DEFAULT_SETTINGS.place;
  s.prayerAdjust = clampNum(s.prayerAdjust, -10, 10, 2);
  s.waterGoal = clampNum(s.waterGoal, 1, 20, 8);
  s.focusMin = clampNum(s.focusMin, 1, 120, 25);
  s.breakMin = clampNum(s.breakMin, 1, 60, 5);
  if (typeof s.aiModel !== "string" || !s.aiModel.trim()) s.aiModel = DEFAULT_SETTINGS.aiModel;
  if (typeof s.icalUrl !== "string") s.icalUrl = "";
  if (!["gemini", "claude", "codex"].includes(s.aiProvider)) s.aiProvider = "gemini";
  if (typeof s.claudeModel !== "string") s.claudeModel = "";
  if (typeof s.codexModel !== "string") s.codexModel = "";
  if (typeof s.eyes !== "boolean") s.eyes = true;
  // Pengguna lama yang mematikan mata mendapat poni polos.
  const rawMascot = raw && typeof raw === "object" ? (raw as Partial<Settings>).mascot : undefined;
  if (rawMascot === undefined && s.eyes === false) s.mascot = "none";
  if (!MASCOTS.some((m) => m.id === s.mascot)) s.mascot = "eyes";
  if (!Array.isArray(s.hiddenPages)) s.hiddenPages = [];
  s.hiddenPages = s.hiddenPages.filter((p) => typeof p === "string" && p !== "music");
  for (const k of ["winNotifications", "hideNotificationText", "osd", "downloadAlerts", "meetingReminder", "batteryAlerts", "recTranscribe", "netAlerts", "recSummary", "autoEco"] as const) {
    if (typeof s[k] !== "boolean") s[k] = DEFAULT_SETTINGS[k];
  }
  if (![0, 20, 30, 45, 60].includes(s.eyeRestMin)) s.eyeRestMin = 0;
  if (!["mic", "system", "both"].includes(s.recSource)) s.recSource = "mic";
  if (!["id", "en", "auto"].includes(s.recLanguage)) s.recLanguage = "id";
  s.notchPos = typeof s.notchPos === "number" && Number.isFinite(s.notchPos) ? Math.min(1, Math.max(0, s.notchPos)) : 0.5;
  if (!["covered", "always", "off"].includes(s.autoHide)) s.autoHide = "covered";
  return s;
}

export async function loadSettings(): Promise<Settings> {
  return normalize(await loadJson<Settings>("settings"));
}

export function saveSettings(s: Settings) {
  return saveJson("settings", JSON.parse(JSON.stringify(s)));
}
