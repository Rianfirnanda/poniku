<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { getVersion } from "@tauri-apps/api/app";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import Palette from "@lucide/svelte/icons/palette";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import MoonStar from "@lucide/svelte/icons/moon-star";
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import Timer from "@lucide/svelte/icons/timer";
  import Keyboard from "@lucide/svelte/icons/keyboard";
  import Info from "@lucide/svelte/icons/info";
  import Search from "@lucide/svelte/icons/search";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import CircleX from "@lucide/svelte/icons/circle-x";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Check from "@lucide/svelte/icons/check";
  import Bell from "@lucide/svelte/icons/bell";
  import Mic from "@lucide/svelte/icons/mic";
  import { hotkeyStatus, invoke, listen, openUrl, type HotkeyInfo } from "../lib/api";
  import {
    ACCENTS,
    DEFAULT_SETTINGS,
    LANGUAGES,
    MASCOTS,
    normalize,
    saveSettings,
    type Accent,
    type Place,
    type Settings,
    type Theme,
  } from "../lib/settings";
  import { METHODS } from "../lib/prayer";
  import { RELEASES, type UpdateInfo } from "../lib/release";
  import { searchPlaces } from "../lib/geocode";
  import { loadIcs, parseIcs } from "../lib/calendar";
  import { testKey, testCli, loginCli, toError, resetModel, AiError } from "../lib/gemini";
  import type { AiProvider } from "../lib/settings";

  const PROVIDERS: { id: AiProvider; label: string; sub: string }[] = [
    { id: "gemini", label: "Gemini", sub: "Kunci gratis dari Google" },
    { id: "claude", label: "Claude Code", sub: "Langganan Claude di laptop" },
    { id: "codex", label: "Codex", sub: "Langganan ChatGPT di laptop" },
  ];
  type CliInfo = { provider: string; path: string | null; version: string | null; account?: string | null };
  let cliInfo = $state<CliInfo[]>([]);
  let cliChecked = $state(false);
  let cliTest = $state<{ state: "idle" | "testing" | "ok" | "error"; msg: string; auth?: boolean }>({ state: "idle", msg: "" });
  async function checkCli() {
    cliChecked = false;
    cliInfo = await invoke<CliInfo[]>("ai_cli_status").catch(() => []);
    cliChecked = true;
  }
  async function runCliTest() {
    cliTest = { state: "testing", msg: "" };
    try {
      const r = await testCli($state.snapshot(s) as Settings);
      cliTest = { state: "ok", msg: tr("Tersambung. Jawaban: {text}", { text: r.slice(0, 60) }) };
    } catch (e) {
      const err = toError(e);
      cliTest = { state: "error", msg: err.message, auth: err instanceof AiError && err.code === "CLI_AUTH" };
    }
  }
  async function cliLogin() {
    try {
      await loginCli(s.aiProvider as "claude" | "codex");
      cliTest = { state: "idle", msg: "" };
      cliLoginOpened = true;
    } catch (e) {
      cliTest = { state: "error", msg: toError(e).message };
    }
  }
  let cliLoginOpened = $state(false);
  import iconUrl from "../assets/icon.svg";
  import Toggle from "./Toggle.svelte";
  import Row from "./Row.svelte";
  import Stepper from "./Stepper.svelte";
  import MascotPreview from "./MascotPreview.svelte";
  import EyePreview from "./EyePreview.svelte";
  import { applyFont, isLight } from "../lib/appearance.svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { tr, setLang } from "../lib/i18n.svelte";
  import { FONTS, EYE_STYLES, type FontId, type Appearance } from "../lib/settings";
  import { PAGES } from "../notch/pages";

  type Section = "general" | "look" | "notif" | "ai" | "prayer" | "calendar" | "focus" | "record" | "keys" | "about";
  const sections: { id: Section; label: string; icon: typeof Info; color: string }[] = [
    { id: "general", label: "Umum", icon: SlidersHorizontal, color: "#8e8e93" },
    { id: "look", label: "Tampilan", icon: Palette, color: "#0a84ff" },
    { id: "notif", label: "Notifikasi", icon: Bell, color: "#ff375f" },
    { id: "ai", label: "Tanya AI", icon: Sparkles, color: "#bf5af2" },
    { id: "prayer", label: "Sholat & Cuaca", icon: MoonStar, color: "#30b0c7" },
    { id: "calendar", label: "Kalender", icon: CalendarDays, color: "#ff453a" },
    { id: "focus", label: "Fokus & Air", icon: Timer, color: "#ff9f0a" },
    { id: "record", label: "Perekam", icon: Mic, color: "#ff453a" },
    { id: "keys", label: "Pintasan", icon: Keyboard, color: "#636366" },
    { id: "about", label: "Tentang", icon: Info, color: "#34c759" },
  ];

  let s = $state<Settings>({ ...DEFAULT_SETTINGS });
  let loaded = $state(false);
  let section = $state<Section>("general");
  let autostart = $state(false);
  let version = $state("");
  let hotkeys = $state<HotkeyInfo[]>([]);

  const accentColor = $derived(ACCENTS[s.accent].color);
  const MODES: [Appearance, string][] = [
    ["dark", "Gelap"],
    ["light", "Terang"],
    ["system", "Ikuti Windows"],
  ];
  $effect(() => {
    if (!loaded) return;
    applyFont(s.font);
    setLang(s.language);
    document.title = tr("Pengaturan Cilukba");
    getCurrentWindow()
      .setTitle(tr("Pengaturan Cilukba"))
      .catch(() => {});
    document.documentElement.dataset.mode = isLight(s.appearance) ? "light" : "dark";
  });

  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  function togglePage(id: string, on: boolean) {
    s.hiddenPages = on ? s.hiddenPages.filter((x) => x !== id) : [...s.hiddenPages, id];
    save();
  }

  function save() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => saveSettings($state.snapshot(s) as Settings).catch(() => {}), 250);
  }

  onMount(() => {
    const hash = location.hash.replace("#", "") as Section;
    if (sections.some((x) => x.id === hash)) section = hash;
    let off: (() => void) | undefined;
    let offData: (() => void) | undefined;
    (async () => {
      s = normalize(await invoke("load_json", { name: "settings" }).catch(() => null));
      loaded = true;
      autostart = await invoke<boolean>("get_autostart").catch(() => false);
      version = await getVersion().catch(() => "");
      hotkeys = await hotkeyStatus();
      notifAccess = await invoke<string>("notification_access").catch(() => "unknown");
      off = await listen<string>("settings-section", (e) => {
        if (sections.some((x) => x.id === e.payload)) section = e.payload as Section;
      });
      // Tokoh bisa diganti langsung dari poni (klik kanan); ikuti tanpa menimpa isian lain.
      offData = await listen<{ name: string; value: unknown }>("data-changed", (e) => {
        if (e.payload.name !== "settings") return;
        const n = normalize(e.payload.value);
        // Posisi dan pilihan perekam bisa diubah langsung dari poni.
        s.notchPos = n.notchPos;
        s.recSource = n.recSource;
        s.recTranscribe = n.recTranscribe;
        if (n.mascot !== s.mascot) {
          s.mascot = n.mascot;
          s.eyes = n.eyes;
        }
      });
      requestAnimationFrame(() => invoke("show_window").catch(() => {}));
      refreshKey();
      checkCli();
    })();
    return () => {
      off?.();
      offData?.();
    };
  });

  /* ---------- Pembaruan ---------- */
  type UpdateState = "idle" | "checking" | "latest" | "found" | "installing" | "error";
  let update = $state<{ state: UpdateState; info: UpdateInfo | null; percent: number }>({ state: "idle", info: null, percent: 0 });
  async function checkUpdate() {
    update = { state: "checking", info: null, percent: 0 };
    try {
      const info = await invoke<UpdateInfo | null>("update_check");
      update = { state: info ? "found" : "latest", info, percent: 0 };
    } catch {
      update = { state: "error", info: null, percent: 0 };
    }
  }
  async function installUpdate() {
    update = { ...update, state: "installing", percent: 0 };
    const off = await listen<number>("update-progress", (e) => (update.percent = e.payload));
    try {
      await invoke("update_install");
    } catch {
      update = { state: "error", info: null, percent: 0 };
    } finally {
      off();
    }
  }
  const updateText = $derived.by(() => {
    switch (update.state) {
      case "checking":
        return tr("Memeriksa...");
      case "latest":
        return tr("Sudah versi terbaru.");
      case "found":
        return tr("Cilukba {v} sudah ada", { v: update.info?.version ?? "" });
      case "installing":
        return tr("Mengunduh {n}%", { n: update.percent });
      case "error":
        return tr("Tidak bisa memeriksa. Cek koneksi internet.");
      default:
        return tr("Versi {v}. Pembaruan dipasang otomatis.", { v: version });
    }
  });

  /* ---------- Umum ---------- */
  function setAutostart(v: boolean) {
    invoke("set_autostart", { on: v }).catch(() => (autostart = !v));
  }
  function setHideFullscreen(v: boolean) {
    s.hideFullscreen = v;
    invoke("set_hide_fullscreen", { on: v }).catch(() => {});
    save();
  }
  function setAutoEco(v: boolean) {
    s.autoEco = v;
    invoke("set_auto_eco", { on: v }).catch(() => {});
    save();
  }
  function setClipboard(v: boolean) {
    s.clipboardHistory = v;
    invoke("clip_set_enabled", { on: v }).catch(() => {});
    save();
  }
  const delays: [Settings["hoverDelay"], string][] = [
    ["fast", "Cepat"],
    ["normal", "Normal"],
    ["slow", "Lambat"],
  ];
  const HIDE: [Settings["autoHide"], string][] = [
    ["covered", "Saat menghalangi"],
    ["always", "Selalu"],
    ["off", "Jangan"],
  ];
  const POSITIONS: [number, string][] = [
    [0.2, "Kiri"],
    [0.5, "Tengah"],
    [0.8, "Kanan"],
  ];
  const EYE_REST = [0, 20, 30, 45, 60];
  const REC_SOURCES: [Settings["recSource"], string][] = [
    ["mic", "Mikrofon"],
    ["system", "Suara laptop"],
    ["both", "Keduanya"],
  ];
  const REC_LANGS: [Settings["recLanguage"], string][] = [
    ["id", "Indonesia"],
    ["en", "Inggris"],
    ["auto", "Otomatis"],
  ];
  const HOTKEY_LABELS: Record<HotkeyInfo["action"], string> = {
    ask: "Buka Tanya AI",
    ocr: "Salin teks dari layar",
    translate: "Terjemahkan teks di layar",
    mic: "Bisukan mikrofon",
    record: "Mulai atau berhenti merekam",
  };
  let notifAccess = $state("unknown");

  /* ---------- Tampilan ---------- */
  const themes: { id: Theme; label: string; sub: string }[] = [
    { id: "macos", label: "macOS", sub: "Grafit lembut" },
    { id: "black", label: "Hitam", sub: "Pekat, menyatu" },
    { id: "artwork", label: "Warna sampul", sub: "Ikut warna lagu" },
  ];

  /* ---------- AI ---------- */
  let keyInput = $state("");
  let keyStatus = $state<{ set: boolean; hint: string }>({ set: false, hint: "" });
  let keyTest = $state<{ state: "idle" | "testing" | "ok" | "fail"; msg: string }>({ state: "idle", msg: "" });
  let models = $state<string[]>([]);

  async function refreshKey() {
    keyStatus = await invoke<{ set: boolean; hint: string }>("api_key_status").catch(() => ({ set: false, hint: "" }));
    if (keyStatus.set) {
      models = await invoke<string[]>("gemini_models")
        .then((m) => m.filter((x) => x.startsWith("gemini")).sort((a, b) => b.localeCompare(a, undefined, { numeric: true })))
        .catch(() => []);
    }
  }
  async function saveKey() {
    const k = keyInput.trim();
    if (!k) return;
    try {
      await invoke("set_api_key", { key: k });
    } catch (e) {
      keyTest = { state: "fail", msg: String(e) };
      return;
    }
    keyInput = "";
    resetModel();
    await refreshKey();
    await runTest();
  }
  async function removeKey() {
    await invoke("set_api_key", { key: "" }).catch(() => {});
    keyTest = { state: "idle", msg: "" };
    models = [];
    await refreshKey();
  }
  async function runTest() {
    keyTest = { state: "testing", msg: "" };
    try {
      await testKey(s.aiModel);
      keyTest = { state: "ok", msg: tr("Kunci berfungsi. Tanya AI siap dipakai.") };
    } catch (e) {
      keyTest = { state: "fail", msg: toError(e).message };
    }
  }

  /* ---------- Sholat ---------- */
  let placeQuery = $state("");
  let placeResults = $state<Place[]>([]);
  let placeBusy = $state(false);
  let placeError = $state("");
  let placeTimer: ReturnType<typeof setTimeout> | undefined;

  function onPlaceInput() {
    clearTimeout(placeTimer);
    placeError = "";
    if (placeQuery.trim().length < 2) {
      placeResults = [];
      return;
    }
    const q = placeQuery;
    placeTimer = setTimeout(async () => {
      placeBusy = true;
      try {
        const r = await searchPlaces(q);
        if (q !== placeQuery) return;
        placeResults = r;
        if (!r.length) placeError = tr("Lokasi tidak ditemukan");
      } catch {
        placeError = tr("Gagal mencari. Periksa internet Anda.");
      } finally {
        placeBusy = false;
      }
    }, 350);
  }
  function pickPlace(p: Place) {
    s.place = p;
    placeQuery = "";
    placeResults = [];
    save();
  }
  function setMethod(m: string) {
    s.prayerMethod = m;
    s.prayerAdjust = METHODS[m]?.defaultAdjust ?? 0;
    save();
  }
  const units: ["c" | "f", string][] = [
    ["c", "Celsius"],
    ["f", "Fahrenheit"],
  ];

  /* ---------- Kalender ---------- */
  let icalDraft = $state("");
  let icalTest = $state<{ state: "idle" | "testing" | "ok" | "fail"; msg: string }>({ state: "idle", msg: "" });
  let icalSynced = false;
  $effect(() => {
    if (loaded && !icalSynced) {
      icalDraft = s.icalUrl;
      icalSynced = true;
    }
  });
  async function saveIcal() {
    const url = icalDraft.trim();
    if (!url) {
      s.icalUrl = "";
      icalTest = { state: "idle", msg: "" };
      save();
      return;
    }
    icalTest = { state: "testing", msg: "" };
    try {
      const text = await loadIcs(url, true);
      const now = new Date();
      const n = parseIcs(text, now, new Date(now.getTime() + 30 * 86_400_000)).length;
      s.icalUrl = url;
      save();
      icalTest = { state: "ok", msg: tr("Terhubung. {n} acara dalam 30 hari ke depan.", { n }) };
    } catch (e) {
      icalTest = { state: "fail", msg: e instanceof Error ? e.message : String(e) };
    }
  }
</script>

<div class="app" style:--accent={accentColor}>
  <aside>
    <div class="brand">
      <img src={iconUrl} alt="" width="28" height="28" />
      <span>Cilukba</span>
    </div>
    <nav>
      {#each sections as x (x.id)}
        <button class:on={section === x.id} onclick={() => (section = x.id)}>
          <span class="ic" style:background={x.color}><x.icon size={13} strokeWidth={2.3} color="#fff" /></span>
          {tr(x.label)}
        </button>
      {/each}
    </nav>
  </aside>

  <main>
    {#if loaded}
      {#key section}
        <div class="page" in:fade={{ duration: 160 }}>
          {#if section === "general"}
            <h1>{tr("Umum")}</h1>
            <div class="group">
              <Row label="Bahasa · Language" sub={tr("Bahasa untuk poni dan jendela ini.")}>
                <div class="seg">
                  {#each [["id", "Indonesia"], ["en", "English"]] as [v, l] (v)}
                    <button
                      class:on={s.language === v}
                      onclick={() => {
                        s.language = v as "id" | "en";
                        // Jawaban AI ikut bahasa baru bila masih memakai bahasa bawaan sebelumnya.
                        if (v === "en" && s.aiLanguage === "Bahasa Indonesia") s.aiLanguage = "English";
                        if (v === "id" && s.aiLanguage === "English") s.aiLanguage = "Bahasa Indonesia";
                        save();
                      }}>{l}</button
                    >
                  {/each}
                </div>
              </Row>
              <Row label={tr("Jalankan saat Windows menyala")} sub={tr("Cilukba langsung siap setiap kali laptop dinyalakan.")}>
                <Toggle label={tr("Jalankan saat Windows menyala")} bind:checked={autostart} onchange={setAutostart} />
              </Row>
              <Row label={tr("Sembunyikan saat layar penuh")} sub={tr("Poni tidak menutupi video, game, atau presentasi.")}>
                <Toggle label={tr("Sembunyikan saat layar penuh")} checked={s.hideFullscreen} onchange={setHideFullscreen} />
              </Row>
              <Row label={tr("Buka saat kursor menyentuh")}>
                <div class="seg">
                  {#each delays as [v, l] (v)}
                    <button
                      class:on={s.hoverDelay === v}
                      onclick={() => {
                        s.hoverDelay = v;
                        save();
                      }}>{tr(l)}</button
                    >
                  {/each}
                </div>
              </Row>
            </div>
            <div class="group">
              <Row label={tr("Sembunyikan otomatis")} sub={tr("Poni menyingkir supaya tab browser bisa diklik. Tahan kursor di tepi atas layar untuk memunculkannya.")} stack>
                <div class="seg">
                  {#each HIDE as [v, l] (v)}
                    <button
                      class:on={s.autoHide === v}
                      onclick={() => {
                        s.autoHide = v;
                        save();
                      }}>{tr(l)}</button
                    >
                  {/each}
                </div>
              </Row>
              <Row label={tr("Posisi poni")} sub={tr("Bisa juga diseret: tahan bagian atas poni lalu geser. Klik dua kali untuk kembali ke tengah.")} stack>
                <div class="seg">
                  {#each POSITIONS as [v, l] (v)}
                    <button
                      class:on={Math.abs(s.notchPos - v) < 0.02}
                      onclick={() => {
                        s.notchPos = v;
                        save();
                      }}>{tr(l)}</button
                    >
                  {/each}
                </div>
              </Row>
            </div>
            <div class="group">
              <Row label={tr("Lirik di poni")} sub={tr("Saat lagu diputar, baris lirik berjalan di poni yang tertutup.")}>
                <Toggle label={tr("Lirik di poni")} bind:checked={s.lyricsInNotch} onchange={save} />
              </Row>
              <Row
                label={tr("Riwayat clipboard")}
                sub={tr("Menyimpan 25 teks terakhir yang Anda salin, hanya di memori. Isi dari pengelola kata sandi dilewati.")}
              >
                <Toggle label={tr("Riwayat clipboard")} checked={s.clipboardHistory} onchange={setClipboard} />
              </Row>
              <Row label={tr("Bunyi pengingat")} sub={tr("Lonceng lembut saat Pomodoro selesai dan masuk waktu sholat.")}>
                <Toggle label={tr("Bunyi pengingat")} bind:checked={s.chime} onchange={save} />
              </Row>
            </div>
          {:else if section === "look"}
            <h1>{tr("Tampilan")}</h1>
            <h2 class="first">{tr("Tema poni")}</h2>
            <p class="hint">{tr("Pilih tokoh yang tinggal di poni. Klik tokohnya untuk menyapa, seret untuk menariknya, klik kanan untuk ganti tokoh.")}</p>
            <div class="mascots">
              {#each MASCOTS as m (m.id)}
                <button
                  class="mascot"
                  class:on={s.mascot === m.id}
                  aria-pressed={s.mascot === m.id}
                  onclick={() => {
                    s.mascot = m.id;
                    s.eyes = m.id === "eyes";
                    save();
                  }}
                >
                  <MascotPreview kind={m.id} active={s.mascot === m.id} />
                  <div class="tlabel">{tr(m.label)}</div>
                  <div class="tsub">{tr(m.sub)}</div>
                </button>
              {/each}
            </div>
            {#if s.mascot === "eyes"}
              <div class="group">
                <Row label={tr("Bentuk mata")} sub={tr("Mata tetap berkedip, melirik, dan berekspresi di semua bentuk.")}>
                  <div class="eyestyles">
                    {#each EYE_STYLES as e (e.id)}
                      <button
                        class="eyestyle"
                        class:on={s.eyeStyle === e.id}
                        aria-pressed={s.eyeStyle === e.id}
                        title={tr(e.label)}
                        onclick={() => {
                          s.eyeStyle = e.id;
                          save();
                        }}
                      >
                        <EyePreview kind={e.id} />
                        <span>{tr(e.label)}</span>
                      </button>
                    {/each}
                  </div>
                </Row>
              </div>
            {/if}
            <h2>{tr("Gaya")}</h2>
            <div class="group">
              <Row label={tr("Mode")} sub={tr("Mode terang memberi poni warna putih saat terbuka. Saat tertutup poni tetap hitam agar menyatu dengan layar.")}>
                <div class="seg">
                  {#each MODES as [v, l] (v)}
                    <button
                      class:on={s.appearance === v}
                      onclick={() => {
                        s.appearance = v;
                        save();
                      }}>{tr(l)}</button
                    >
                  {/each}
                </div>
              </Row>
              <Row label={tr("Huruf")} sub={tr("Dipakai di poni dan jendela ini.")}>
                <select
                  class="select"
                  bind:value={s.font}
                  onchange={save}
                  style:font-family={FONTS[s.font].stack}
                >
                  {#each Object.entries(FONTS) as [k, f] (k)}
                    <option value={k as FontId} style:font-family={f.stack}>{f.label}</option>
                  {/each}
                </select>
              </Row>
            </div>
            <div class="themes">
              {#each themes as t (t.id)}
                <button
                  class="theme"
                  class:on={s.theme === t.id}
                  onclick={() => {
                    s.theme = t.id;
                    save();
                  }}
                >
                  <div class="preview" data-theme={t.id}>
                    <div class="pv-notch">
                      <span class="pv-art"></span>
                      <span class="pv-line"></span>
                      <span class="pv-eq"><i></i><i></i><i></i></span>
                    </div>
                  </div>
                  <div class="tlabel">{tr(t.label)}</div>
                  <div class="tsub">{tr(t.sub)}</div>
                </button>
              {/each}
            </div>
            <div class="group">
              <Row
                label={tr("Warna aksen")}
                sub={s.theme === "artwork" ? tr("Gaya Warna sampul memakai warna dari sampul lagu.") : tr(ACCENTS[s.accent].label)}
              >
                <div class="swatches">
                  {#each Object.entries(ACCENTS) as [k, a] (k)}
                    <button
                      class="sw"
                      class:on={s.accent === k}
                      style:background={a.color}
                      title={tr(a.label)}
                      aria-label={tr(a.label)}
                      onclick={() => {
                        s.accent = k as Accent;
                        save();
                      }}
                    >
                      {#if s.accent === k}<Check size={11} strokeWidth={3.2} color={k === "yellow" ? "#1c1c1e" : "#fff"} />{/if}
                    </button>
                  {/each}
                </div>
              </Row>
              <Row label={tr("Kurangi gerakan")} sub={tr("Matikan animasi pegas dan transisi.")}>
                <Toggle label={tr("Kurangi gerakan")} bind:checked={s.reduceMotion} onchange={save} />
              </Row>
              <Row label={tr("Hemat otomatis")} sub={tr("Kurangi gerakan sendiri saat laptop sedang sibuk atau Penghemat Baterai menyala.")}>
                <Toggle label={tr("Hemat otomatis")} checked={s.autoEco} onchange={setAutoEco} />
              </Row>
            </div>
            <h2>{tr("Halaman di poni")}</h2>
            <div class="group">
              {#each PAGES.filter((p) => p.id !== "music" && p.id !== "ask") as p (p.id)}
                <Row label={tr(p.title)}>
                  <Toggle label={tr(p.title)} checked={!s.hiddenPages.includes(p.id)} onchange={(on: boolean) => togglePage(p.id, on)} />
                </Row>
              {/each}
            </div>
          {:else if section === "ai"}
            <h1>{tr("Tanya AI")}</h1>
            <p class="lead">{tr("Pilih otak AI untuk Tanya dan Terjemah. Gemini memakai kunci gratis, sedangkan Claude Code dan Codex memakai langganan yang sudah masuk di laptop ini.")}</p>
            <div class="providers">
              {#each PROVIDERS as p (p.id)}
                {@const info = cliInfo.find((c) => c.provider === p.id)}
                <button
                  class="provider"
                  class:on={s.aiProvider === p.id}
                  aria-pressed={s.aiProvider === p.id}
                  onclick={() => {
                    s.aiProvider = p.id;
                    cliTest = { state: "idle", msg: "" };
                    save();
                  }}
                >
                  <span class="pname">{p.label}</span>
                  <span class="psub">{tr(p.sub)}</span>
                  {#if p.id !== "gemini"}
                    <span class="pstat" data-ok={!!info?.path}>
                      {#if !cliChecked}{tr("Memeriksa…")}{:else if info?.path}{tr("Terpasang")}{info.version ? ` · ${info.version.match(/\d+\.\d+\.\d+/)?.[0] ?? info.version}` : ""}{:else}{tr("Belum terpasang")}{/if}
                    </span>
                  {:else}
                    <span class="pstat" data-ok={keyStatus.set}>{keyStatus.set ? tr("Kunci tersimpan") : tr("Butuh kunci")}</span>
                  {/if}
                </button>
              {/each}
            </div>
            {#if s.aiProvider === "gemini"}
            <div class="group">
                <Row label={tr("Kunci Gemini")} sub={keyStatus.set ? `Tersimpan terenkripsi (${keyStatus.hint})` : tr("Belum diatur")}>
                  {#if keyStatus.set}
                    <button class="btn" onclick={runTest} disabled={keyTest.state === "testing"}>{tr("Uji")}</button>
                    <button class="btn" onclick={removeKey}>{tr("Hapus")}</button>
                  {/if}
                </Row>
                <Row label={keyStatus.set ? tr("Ganti kunci") : tr("Tempel kunci di sini")} stack>
                  <form
                    class="inline"
                    onsubmit={(e) => {
                      e.preventDefault();
                      saveKey();
                    }}
                  >
                    <input class="input" type="password" bind:value={keyInput} placeholder="AIza…" autocomplete="off" spellcheck="false" />
                    <button class="btn primary" type="submit" disabled={!keyInput.trim()}>{tr("Simpan")}</button>
                  </form>
                  {#if keyTest.state !== "idle"}
                    <div class="status" data-state={keyTest.state}>
                      {#if keyTest.state === "testing"}<LoaderCircle size={14} class="spin" /> {tr("Menguji kunci…")}
                      {:else if keyTest.state === "ok"}<CircleCheck size={14} /> {keyTest.msg}
                      {:else}<CircleX size={14} /> {keyTest.msg}{/if}
                    </div>
                  {/if}
                </Row>
              </div>
              <div class="help">
                <div class="help-title">{tr("Cara mendapatkan kunci gratis")}</div>
                <ol>
                  <li>{tr("Buka Google AI Studio, lalu masuk dengan akun Google Anda.")}</li>
                  <li>{tr("Klik")} <b>Create API key</b>{tr(", lalu salin kuncinya.")}</li>
                  <li>{tr("Tempel di kolom di atas, lalu klik")} <b>{tr("Simpan")}</b>.</li>
                </ol>
                <button class="btn" onclick={() => openUrl("https://aistudio.google.com/apikey")}
                  >{tr("Buka Google AI Studio")} <ExternalLink size={12} /></button
                >
              </div>
            {:else}
              {@const info = cliInfo.find((c) => c.provider === s.aiProvider)}
              <div class="group">
                <Row label={tr("Program")} sub={info?.path ?? tr("Tidak ditemukan di laptop ini")}>
                  <button class="btn" onclick={checkCli}>{tr("Periksa ulang")}</button>
                  <button class="btn" onclick={() => { cliLoginOpened = false; runCliTest(); }} disabled={!info?.path || cliTest.state === "testing"}>{tr("Uji")}</button>
                </Row>
                {#if info?.path}
                  <Row label={tr("Akun")} sub={s.aiProvider === "claude" ? (info.account ? tr(info.account) : tr("Tidak terbaca")) : tr("Akun ChatGPT yang masuk di Codex")}>
                    <button class="btn" onclick={cliLogin}>{s.aiProvider === "claude" ? tr("Ganti akun") : tr("Masuk ulang")}</button>
                  </Row>
                {/if}
                <Row label={tr("Model")} sub={s.aiProvider === "claude" ? tr("Bawaan mengikuti paket langganan Claude Anda.") : tr("Kosongkan untuk memakai model bawaan akun ChatGPT Anda.")}>
                  {#if s.aiProvider === "claude"}
                    <select class="select" bind:value={s.claudeModel} onchange={save}>
                      <option value="">{tr("Bawaan")}</option>
                      <option value="sonnet">Sonnet</option>
                      <option value="opus">Opus</option>
                      <option value="haiku">{tr("Haiku (cepat)")}</option>
                    </select>
                  {:else}
                    <input class="input narrow" bind:value={s.codexModel} onchange={save} placeholder={tr("Bawaan")} spellcheck="false" />
                  {/if}
                </Row>
                {#if cliTest.state !== "idle"}
                  <Row label={tr("Hasil uji")} stack>
                    <div class="status" data-state={cliTest.state}>
                      {#if cliTest.state === "testing"}<LoaderCircle size={14} class="spin" /> {tr("Menghubungi")} {PROVIDERS.find((p) => p.id === s.aiProvider)?.label}…
                      {:else if cliTest.state === "ok"}<CircleCheck size={14} /> {cliTest.msg}
                      {:else}<CircleX size={14} /> {cliTest.msg}{/if}
                    </div>
                    {#if cliTest.auth}
                      <div><button class="btn primary" onclick={cliLogin}>{tr("Masuk ulang")}</button></div>
                    {/if}
                  </Row>
                {/if}
                {#if cliLoginOpened && cliTest.state === "idle"}
                  <Row label={tr("Masuk ulang")} stack>
                    <div class="status">{tr("Selesaikan masuk di jendela Terminal dan browser yang terbuka, tutup jendelanya, lalu klik Periksa ulang dan Uji.")}</div>
                  </Row>
                {/if}
              </div>
              {#if !info?.path && cliChecked}
                <div class="help">
                  <div class="help-title">{tr("Cara memasang")} {s.aiProvider === "claude" ? "Claude Code" : "Codex"}</div>
                  <ol>
                    {#if s.aiProvider === "claude"}
                      <li>{tr("Pasang Claude Code dari situs resminya.")}</li>
                      <li>{tr("Jalankan")} <b>claude</b> {tr("sekali di Terminal, lalu masuk dengan akun Claude Pro atau Max Anda.")}</li>
                    {:else}
                      <li>{tr("Pasang Codex CLI dari situs resminya.")}</li>
                      <li>{tr("Jalankan")} <b>codex</b> {tr("sekali di Terminal, lalu masuk dengan akun ChatGPT Anda.")}</li>
                    {/if}
                    <li>{tr("Kembali ke sini dan klik")} <b>{tr("Periksa ulang")}</b>.</li>
                  </ol>
                  <button class="btn" onclick={() => openUrl(s.aiProvider === "claude" ? "https://docs.anthropic.com/en/docs/claude-code/setup" : "https://developers.openai.com/codex/cli")}
                    >{tr("Buka panduan")} <ExternalLink size={12} /></button
                  >
                </div>
              {/if}
            {/if}
            <div class="group">
              {#if s.aiProvider === "gemini"}
              <Row label={tr("Model")} sub={tr("Bila model ini tidak tersedia, Cilukba memilih model flash terbaru secara otomatis.")}>
                <input
                  class="input narrow"
                  list="models"
                  bind:value={s.aiModel}
                  onchange={() => {
                    resetModel();
                    save();
                  }}
                  spellcheck="false"
                />
                <datalist id="models">
                  {#each models as m (m)}<option value={m}></option>{/each}
                </datalist>
              </Row>
              {/if}
              <Row label={tr("Bahasa jawaban")}>
                <select class="select" bind:value={s.aiLanguage} onchange={save}>
                  <option value="Bahasa Indonesia">{tr("Indonesia")}</option>
                  <option value="English">{tr("Inggris")}</option>
                </select>
              </Row>
              <Row label={tr("Terjemahkan ke")}>
                <select class="select" bind:value={s.translateTarget} onchange={save}>
                  {#each LANGUAGES as l (l.code)}<option value={l.code}>{tr(l.label)}</option>{/each}
                </select>
              </Row>
            </div>
            <p class="note">
              {#if s.aiProvider === "gemini"}
              {tr("Teks yang Anda tanyakan atau terjemahkan dikirim ke Google Gemini. Pada paket gratis, Google dapat memakai teks tersebut untuk meningkatkan layanannya. Jangan kirim data rahasia.")}
              {:else}
              {tr(s.aiProvider === "claude" ? "Pertanyaan dikirim ke Anthropic memakai akun yang masuk di Claude Code dan dihitung dalam kuota langganan Anda. Cilukba menjalankannya dengan semua alat dimatikan, jadi ia tidak bisa membuka berkas atau menjalankan perintah." : "Pertanyaan dikirim ke OpenAI memakai akun yang masuk di Codex dan dihitung dalam kuota langganan Anda. Cilukba menjalankannya di folder kosong dalam mode hanya-baca, jadi ia tidak bisa mengubah berkas di laptop.")}
              {/if}
            </p>
          {:else if section === "prayer"}
            <h1>{tr("Sholat & Cuaca")}</h1>
            <div class="group">
              <Row label={tr("Lokasi")} sub="{s.place.name}{s.place.region ? ` · ${s.place.region}` : ''}" stack>
                <div class="search">
                  <Search size={14} />
                  <input bind:value={placeQuery} oninput={onPlaceInput} placeholder={tr("Cari kota atau kabupaten")} spellcheck="false" />
                  {#if placeBusy}<LoaderCircle size={14} class="spin" />{/if}
                </div>
                {#if placeResults.length}
                  <ul class="results">
                    {#each placeResults as p (p.lat + "," + p.lon)}
                      <li>
                        <button onclick={() => pickPlace(p)}>
                          <MapPin size={13} />
                          <span class="pname">{p.name}</span>
                          <span class="pregion">{p.region}</span>
                        </button>
                      </li>
                    {/each}
                  </ul>
                {:else if placeError}
                  <div class="status" data-state="fail">{placeError}</div>
                {/if}
              </Row>
            </div>
            <div class="group">
              <Row label={tr("Metode perhitungan")}>
                <select class="select" value={s.prayerMethod} onchange={(e) => setMethod(e.currentTarget.value)}>
                  {#each Object.entries(METHODS) as [k, m] (k)}<option value={k}>{tr(m.label)}</option>{/each}
                </select>
              </Row>
              <Row label={tr("Penyesuaian (ihtiyat)")} sub={tr("Kemenag menambahkan 2 menit sebagai kehati-hatian.")}>
                <Stepper bind:value={s.prayerAdjust} min={-10} max={10} suffix=" mnt" onchange={save} />
              </Row>
              <Row label={tr("Pengingat waktu sholat")} sub={tr("Poni memberi tahu saat masuk waktu sholat.")}>
                <Toggle label={tr("Pengingat waktu sholat")} bind:checked={s.prayerReminder} onchange={save} />
              </Row>
              <Row label={tr("Satuan suhu")}>
                <div class="seg">
                  {#each units as [v, l] (v)}
                    <button
                      class:on={s.tempUnit === v}
                      onclick={() => {
                        s.tempUnit = v;
                        save();
                      }}>{tr(l)}</button
                    >
                  {/each}
                </div>
              </Row>
            </div>
            <p class="note">
              {tr("Waktu sholat dihitung di laptop ini dari posisi matahari. Data cuaca dari MET Norway (CC BY 4.0), pencarian lokasi dari Open-Meteo.")}
            </p>
          {:else if section === "calendar"}
            <h1>{tr("Kalender")}</h1>
            <p class="lead">{tr("Tampilkan acara Google Calendar, atau kalender lain berformat iCal, di poni.")}</p>
            <div class="group">
              <Row label={tr("Alamat iCal rahasia")} stack>
                <form
                  class="inline"
                  onsubmit={(e) => {
                    e.preventDefault();
                    saveIcal();
                  }}
                >
                  <input
                    class="input"
                    bind:value={icalDraft}
                    placeholder="https://calendar.google.com/calendar/ical/…/basic.ics"
                    spellcheck="false"
                  />
                  <button class="btn primary" type="submit" disabled={icalTest.state === "testing"}
                    >{icalDraft.trim() ? tr("Simpan") : tr("Lepas")}</button
                  >
                </form>
                {#if icalTest.state !== "idle"}
                  <div class="status" data-state={icalTest.state}>
                    {#if icalTest.state === "testing"}<LoaderCircle size={14} class="spin" /> {tr("Memeriksa kalender…")}
                    {:else if icalTest.state === "ok"}<CircleCheck size={14} /> {icalTest.msg}
                    {:else}<CircleX size={14} /> {icalTest.msg}{/if}
                  </div>
                {/if}
              </Row>
            </div>
            <div class="help">
              <div class="help-title">{tr("Cara mengambil alamatnya dari Google Calendar")}</div>
              <ol>
                <li>{tr("Buka Google Calendar di browser, klik ikon roda gigi, lalu")} <b>{tr("Setelan")}</b>.</li>
                <li>{tr("Di kiri, pilih kalender Anda di bagian")} <b>{tr("Setelan untuk kalender saya")}</b>.</li>
                <li>{tr("Gulir ke")} <b>{tr("Integrasikan kalender")}</b>{tr(", lalu salin")} <b>{tr("Alamat rahasia dalam format iCal")}</b>.</li>
              </ol>
              <button class="btn" onclick={() => openUrl("https://calendar.google.com/calendar/r/settings")}
                >{tr("Buka setelan Google Calendar")} <ExternalLink size={12} /></button
              >
            </div>
            <p class="note">{tr("Alamat rahasia memberi akses baca ke kalender Anda. Cilukba hanya menyimpannya di laptop ini.")}</p>
          {:else if section === "focus"}
            <h1>{tr("Fokus & Air")}</h1>
            <div class="group">
              <Row label={tr("Durasi fokus")}><Stepper bind:value={s.focusMin} min={1} max={120} suffix=" mnt" onchange={save} /></Row>
              <Row label={tr("Durasi istirahat")}><Stepper bind:value={s.breakMin} min={1} max={60} suffix=" mnt" onchange={save} /></Row>
            </div>
            <div class="group">
              <Row label={tr("Target minum per hari")} sub={tr("Hitungan kembali ke nol setiap hari.")}>
                <Stepper bind:value={s.waterGoal} min={1} max={20} suffix=" gelas" onchange={save} />
              </Row>
            </div>
          {:else if section === "notif"}
            <h1>{tr("Notifikasi")}</h1>
            <div class="group">
              <Row label={tr("Notifikasi Windows")} sub={tr("Pesan WhatsApp, email, dan lainnya muncul dari poni.")}>
                <Toggle label={tr("Notifikasi Windows")} bind:checked={s.winNotifications} onchange={save} />
              </Row>
              {#if s.winNotifications && notifAccess === "denied"}
                <Row label={tr("Izin belum diberikan")} sub={tr("Nyalakan akses notifikasi di Pengaturan Windows.")}>
                  <button class="btn" onclick={() => openUrl("ms-settings:privacy-notifications")}>{tr("Buka")} <ExternalLink size={12} /></button>
                </Row>
              {/if}
              <Row label={tr("Sembunyikan isi pesan")} sub={tr("Hanya nama aplikasinya yang tampil. Cocok saat layar dilihat orang lain.")}>
                <Toggle label={tr("Sembunyikan isi pesan")} bind:checked={s.hideNotificationText} onchange={save} />
              </Row>
            </div>
            <div class="group">
              <Row label={tr("Volume dan kecerahan")} sub={tr("Tampil di poni saat Anda mengubahnya.")}>
                <Toggle label={tr("Volume dan kecerahan")} bind:checked={s.osd} onchange={save} />
              </Row>
              <Row label={tr("Unduhan selesai")} sub={tr("Dengan tombol untuk langsung membuka berkasnya.")}>
                <Toggle label={tr("Unduhan selesai")} bind:checked={s.downloadAlerts} onchange={save} />
              </Row>
              <Row label={tr("Pengingat rapat")} sub={tr("5 menit sebelum acara di kalender, dengan tombol gabung.")}>
                <Toggle label={tr("Pengingat rapat")} bind:checked={s.meetingReminder} onchange={save} />
              </Row>
              <Row label={tr("Pantau internet")} sub={tr("Diberi tahu saat internet putus, tersambung lagi, atau lambat.")}>
                <Toggle label={tr("Pantau internet")} bind:checked={s.netAlerts} onchange={save} />
              </Row>
              <Row label={tr("Peringatan baterai")} sub={tr("Saat charger dipasang dan saat baterai hampir habis.")}>
                <Toggle label={tr("Peringatan baterai")} bind:checked={s.batteryAlerts} onchange={save} />
              </Row>
              <Row label={tr("Istirahat mata")} sub={tr("Ingatkan untuk melihat jauh sebentar, setiap sekian menit.")} stack>
                <div class="seg">
                  {#each EYE_REST as v (v)}
                    <button
                      class:on={s.eyeRestMin === v}
                      onclick={() => {
                        s.eyeRestMin = v;
                        save();
                      }}>{v ? `${v} ${tr("mnt")}` : tr("Mati")}</button
                    >
                  {/each}
                </div>
              </Row>
            </div>
          {:else if section === "record"}
            <h1>{tr("Perekam")}</h1>
            <div class="group">
              <Row label={tr("Sumber suara")} sub={tr("Suara laptop berguna untuk merekam rapat atau video.")} stack>
                <div class="seg">
                  {#each REC_SOURCES as [v, l] (v)}
                    <button
                      class:on={s.recSource === v}
                      onclick={() => {
                        s.recSource = v;
                        save();
                      }}>{tr(l)}</button
                    >
                  {/each}
                </div>
              </Row>
              <Row label={tr("Ubah jadi teks langsung")} sub={tr("Memakai kunci Gemini Anda (bagian Tanya AI).")}>
                <Toggle label={tr("Ubah jadi teks langsung")} bind:checked={s.recTranscribe} onchange={save} />
              </Row>
              <Row label={tr("Bahasa yang diucapkan")}>
                <div class="seg">
                  {#each REC_LANGS as [v, l] (v)}
                    <button
                      class:on={s.recLanguage === v}
                      onclick={() => {
                        s.recLanguage = v;
                        save();
                      }}>{tr(l)}</button
                    >
                  {/each}
                </div>
              </Row>
              <Row label={tr("Rangkum otomatis")} sub={tr("Setelah merekam, AI membuat ringkasan dan daftar tugas. Memakai AI yang dipilih di Tanya AI.")}>
                <Toggle label={tr("Rangkum otomatis")} bind:checked={s.recSummary} onchange={save} />
              </Row>
              <Row label={tr("Folder rekaman")} sub={tr("Folder Cilukba di dalam Musik.")}>
                <button class="btn" onclick={() => invoke("rec_folder").catch(() => {})}>{tr("Buka folder")}</button>
              </Row>
            </div>
            <p class="note">{tr("Rekaman disimpan di laptop ini. Bila teks langsung aktif, potongan suaranya dikirim ke Google untuk diubah menjadi teks.")}</p>
          {:else if section === "keys"}
            <h1>{tr("Pintasan")}</h1>
            <div class="group">
              {#each hotkeys as h (h.keys)}
                <Row
                  label={tr(HOTKEY_LABELS[h.action])}
                  sub={h.ok ? undefined : tr("Semua kombinasi sedang dipakai aplikasi lain. Tutup aplikasi itu, lalu jalankan ulang Cilukba.")}
                >
                  <span class="keys">
                    {#each h.keys.split(" + ") as k, i (i)}{#if i > 0}<span class="plus">+</span>{/if}<kbd>{tr(k)}</kbd>{/each}
                  </span>
                  {#if !h.ok}<CircleX size={15} color="#ff453a" />{/if}
                </Row>
              {/each}
              <Row label={tr("Tutup poni")}><span class="keys"><kbd>Esc</kbd></span></Row>
              <Row label={tr("Pindah halaman di poni")} sub={tr("Bisa juga geser dua jari di touchpad.")}><span class="keys"><kbd>&larr;</kbd><kbd>&rarr;</kbd></span></Row>
            </div>
          {:else}
            <h1>{tr("Tentang")}</h1>
            <div class="about">
              <img src={iconUrl} alt="" width="84" height="84" />
              <div class="aname">Cilukba</div>
              <div class="aver">{tr("Versi")} {version}</div>
              <div class="credit">
                {tr("Dibuat oleh")}
                <button onclick={() => openUrl("https://rianfirnanda.vercel.app")}>Rian Firnanda Irsyadani <ExternalLink size={11} /></button>
              </div>
              <p>{tr("Poni kecil yang hidup di bagian atas layar Windows. Semua data Anda disimpan di laptop ini, tanpa akun dan tanpa pelacakan.")}</p>
              <div class="arow">
                <button class="btn" onclick={() => openUrl("https://github.com/Rianfirnanda/cilukba")}>{tr("Halaman GitHub")} <ExternalLink size={12} /></button>
              </div>
            </div>
            <div class="group">
              <Row label={tr("Pembaruan")} sub={updateText}>
                {#if update.state === "found" && update.info?.installable}
                  <button class="btn primary" onclick={installUpdate}>{tr("Pasang")}</button>
                {:else if update.state === "found"}
                  <button class="btn primary" onclick={() => openUrl(RELEASES)}>{tr("Unduh")}</button>
                {:else}
                  <button class="btn" disabled={update.state === "checking" || update.state === "installing"} onclick={checkUpdate}>{tr("Periksa")}</button>
                {/if}
              </Row>
            </div>
            <div class="group">
              <Row label={tr("Lirik")} sub="LRCLIB" />
              <Row label={tr("Cuaca")} sub={tr("MET Norway, lisensi CC BY 4.0")} />
              <Row label={tr("Pencarian lokasi")} sub="Open-Meteo" />
              <Row label={tr("Kurs mata uang")} sub={tr("ExchangeRate-API, cadangan Frankfurter")} />
              <Row label={tr("Tanya AI dan terjemahan")} sub={tr("Google Gemini, memakai kunci Anda sendiri")} />
            </div>
            <div class="group">
              <Row label={tr("Keluar dari Cilukba")} sub={tr("Poni hilang sampai Cilukba dijalankan lagi.")}>
                <button class="btn danger" onclick={() => invoke("quit_app")}>{tr("Keluar")}</button>
              </Row>
            </div>
          {/if}
        </div>
      {/key}
    {/if}
  </main>
</div>

<style>
  .app {
    display: flex;
    height: 100%;
  }
  aside {
    flex: none;
    width: 216px;
    background: var(--sidebar);
    border-right: 0.5px solid var(--hair);
    padding: 14px 10px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 2px 8px;
    font-size: 15px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 30px;
    padding: 0 8px;
    border-radius: 7px;
    font-size: 13px;
    text-align: left;
    color: var(--text);
  }
  nav button:hover {
    background: var(--sel);
  }
  nav button.on {
    background: var(--accent);
    color: #fff;
  }
  .ic {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 5px;
    box-shadow: inset 0 0.5px 0 rgba(255, 255, 255, 0.25);
  }

  main {
    flex: 1;
    overflow-y: auto;
  }
  .page {
    max-width: 620px;
    margin: 0 auto;
    padding: 26px 30px 40px;
  }
  h1 {
    font-size: 21px;
    font-weight: 700;
    letter-spacing: -0.025em;
    margin-bottom: 16px;
  }
  h2 {
    font-size: 13px;
    font-weight: 650;
    color: var(--text-2);
    margin: 4px 0 8px 4px;
  }
  .lead {
    color: var(--text-2);
    margin: -6px 0 16px;
  }
  .note {
    font-size: 11.5px;
    color: var(--text-3);
    margin-top: -6px;
    margin-bottom: 18px;
    padding: 0 4px;
  }
  .group {
    background: var(--card);
    border-radius: 10px;
    border: 0.5px solid var(--hair);
    box-shadow: var(--shadow);
    margin-bottom: 18px;
    overflow: hidden;
  }

  .btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 12px;
    border-radius: 7px;
    background: var(--fill);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
  }
  .btn:hover {
    filter: brightness(1.08);
  }
  .btn:active {
    transform: scale(0.97);
  }
  .btn.primary {
    background: var(--accent);
    color: #fff;
  }
  .btn.danger {
    color: #ff453a;
  }
  .btn:disabled {
    opacity: 0.45;
    pointer-events: none;
  }

  .input,
  .select {
    height: 28px;
    padding: 0 10px;
    border-radius: 7px;
    background: var(--field);
    border: 0.5px solid var(--field-edge);
    color: var(--text);
    font-size: 13px;
    outline: none;
  }
  .input {
    flex: 1;
    min-width: 0;
  }
  .input.narrow {
    width: 220px;
    flex: none;
  }
  .input:focus,
  .select:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
  }
  .inline {
    display: flex;
    gap: 8px;
  }

  .seg {
    display: flex;
    padding: 2px;
    border-radius: 8px;
    background: var(--fill-2);
  }
  .seg button {
    height: 24px;
    padding: 0 12px;
    border-radius: 6px;
    font-size: 12px;
    color: var(--text-2);
  }
  .seg button.on {
    background: var(--card);
    color: var(--text);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.18);
  }

  .status {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    font-size: 12px;
    color: var(--text-2);
    overflow-wrap: anywhere;
  }
  .status :global(svg) {
    flex: none;
  }
  .status[data-state="ok"] {
    color: #248a3d;
  }
  .status[data-state="fail"] {
    color: #d70015;
  }
  :global(:root[data-mode="dark"]) .status[data-state="ok"] {
    color: #30d158;
  }
  :global(:root[data-mode="dark"]) .status[data-state="fail"] {
    color: #ff453a;
  }

  .help {
    padding: 14px 16px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--accent) 8%, transparent);
    border: 0.5px solid color-mix(in srgb, var(--accent) 22%, transparent);
    margin-bottom: 18px;
  }
  .help-title {
    font-weight: 600;
    margin-bottom: 6px;
  }
  .help ol {
    margin: 0 0 10px 18px;
    color: var(--text-2);
    font-size: 12.5px;
    line-height: 1.7;
  }
  .help b {
    color: var(--text);
    font-weight: 600;
  }

  h2.first {
    margin-top: -4px;
  }
  .hint {
    font-size: 11.5px;
    color: var(--text-3);
    margin: -4px 0 10px 4px;
    line-height: 1.45;
  }
  .mascots {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px;
    margin-bottom: 18px;
  }
  .mascot {
    text-align: center;
    padding: 0;
    border-radius: 14px;
  }
  .mascot :global(.pv) {
    outline: 2px solid transparent;
    outline-offset: -2px;
    transition:
      outline-color 0.2s,
      transform 0.3s var(--spring, ease);
  }
  .mascot:hover :global(.pv) {
    transform: translateY(-2px);
  }
  .mascot.on :global(.pv) {
    outline-color: var(--accent);
  }
  .mascot .tsub {
    line-height: 1.3;
    padding: 0 2px;
  }
  .themes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
    margin-bottom: 18px;
  }
  .theme {
    text-align: center;
    padding: 0;
  }
  .preview {
    position: relative;
    height: 86px;
    border-radius: 10px;
    background: linear-gradient(135deg, #5a7bd8, #b06ab3 60%, #f2a65a);
    border: 2px solid transparent;
    outline: 0.5px solid var(--hair);
    display: flex;
    justify-content: center;
    transition: border-color 0.2s;
    overflow: hidden;
  }
  .theme.on .preview {
    border-color: var(--accent);
  }
  .pv-notch {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 20px;
    padding: 0 8px;
    border-radius: 0 0 10px 10px;
    background: rgb(28 28 30 / 0.96);
  }
  .preview[data-theme="black"] .pv-notch {
    background: #000;
  }
  .preview[data-theme="artwork"] .pv-notch {
    background:
      radial-gradient(100% 140% at 0 0, rgba(255, 120, 80, 0.55), transparent 60%),
      radial-gradient(100% 140% at 100% 100%, rgba(140, 90, 255, 0.5), transparent 60%),
      #111;
  }
  .pv-art {
    width: 10px;
    height: 10px;
    border-radius: 3px;
    background: linear-gradient(135deg, #ff8a5b, #c85bff);
  }
  .pv-line {
    width: 46px;
    height: 4px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.75);
  }
  .pv-eq {
    display: flex;
    gap: 1.5px;
    align-items: center;
  }
  .pv-eq i {
    width: 2px;
    height: 8px;
    border-radius: 1px;
    background: var(--accent);
  }
  .preview[data-theme="artwork"] .pv-eq i {
    background: #ff8a5b;
  }
  .pv-eq i:nth-child(2) {
    height: 5px;
  }
  .tlabel {
    margin-top: 7px;
    font-size: 12.5px;
    font-weight: 600;
  }
  .tsub {
    font-size: 11px;
    color: var(--text-2);
  }

  .eyestyles {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    justify-content: flex-end;
  }
  .eyestyle {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 6px 6px 5px;
    border-radius: 10px;
    font-size: 10.5px;
    color: var(--text-2);
    outline: 2px solid transparent;
    outline-offset: -2px;
    transition: outline-color 0.2s, background 0.2s;
  }
  .eyestyle:hover {
    background: var(--fill-2);
  }
  .eyestyle.on {
    outline-color: var(--accent);
    color: var(--text);
  }
  .providers {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 10px;
    margin-bottom: 16px;
  }
  .provider {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    padding: 12px 12px 11px;
    border-radius: 12px;
    text-align: left;
    background: var(--fill-3, rgba(255, 255, 255, 0.05));
    outline: 2px solid transparent;
    outline-offset: -2px;
    transition:
      outline-color 0.2s,
      background 0.2s;
  }
  .provider:hover {
    background: var(--fill-2, rgba(255, 255, 255, 0.08));
  }
  .provider.on {
    outline-color: var(--accent);
  }
  .pname {
    font-size: 13px;
    font-weight: 650;
  }
  .psub {
    font-size: 11px;
    color: var(--text-2);
  }
  .pstat {
    margin-top: 4px;
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 7px;
    border-radius: 6px;
    color: var(--text-2);
    background: var(--fill-2, rgba(255, 255, 255, 0.08));
  }
  .pstat[data-ok="true"] {
    color: #30d158;
    background: rgba(48, 209, 88, 0.12);
  }
  .swatches {
    display: flex;
    gap: 7px;
  }
  .sw {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.15);
    transition: transform 0.2s var(--spring);
  }
  .sw:hover {
    transform: scale(1.12);
  }
  .sw.on {
    box-shadow:
      0 0 0 2px var(--card),
      0 0 0 3.5px color-mix(in srgb, var(--text) 30%, transparent);
  }

  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 10px;
    border-radius: 7px;
    background: var(--field);
    border: 0.5px solid var(--field-edge);
    color: var(--text-3);
  }
  .search:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
  }
  .search input {
    flex: 1;
    background: none;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 13px;
  }
  .results {
    list-style: none;
    border-radius: 8px;
    border: 0.5px solid var(--hair);
    overflow: hidden;
  }
  .results button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 10px;
    text-align: left;
    color: var(--text-2);
  }
  .results li + li {
    border-top: 0.5px solid var(--hair);
  }
  .results button:hover {
    background: var(--sel);
  }
  .pname {
    color: var(--text);
    font-weight: 550;
  }
  .pregion {
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .keys {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .plus {
    color: var(--text-3);
    font-size: 11px;
  }
  kbd {
    font-family: inherit;
    font-size: 11.5px;
    font-weight: 550;
    min-width: 24px;
    height: 22px;
    padding: 0 7px;
    display: inline-grid;
    place-items: center;
    border-radius: 6px;
    background: var(--card);
    border: 0.5px solid var(--field-edge);
    box-shadow: 0 1px 0 var(--field-edge);
  }

  .about {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 6px 0 22px;
  }
  .aname {
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin-top: 10px;
  }
  .aver {
    font-size: 12px;
    color: var(--text-2);
  }
  .credit {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 4px;
    margin-top: 8px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .credit button {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    font-weight: 600;
    color: var(--accent);
    cursor: pointer;
  }
  .credit button:hover {
    text-decoration: underline;
  }
  .about p {
    max-width: 420px;
    margin: 10px 0 14px;
    color: var(--text-2);
  }
  .arow {
    display: flex;
    gap: 8px;
  }
  :global(.spin) {
    animation: spin 0.9s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
