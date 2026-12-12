<script lang="ts">
  import { tr, setLang } from "../lib/i18n.svelte";
  import { onMount, tick, untrack } from "svelte";
  import { isLight, applyFont } from "../lib/appearance.svelte";
  import { fade, fly } from "svelte/transition";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { invoke, listen } from "../lib/api";
  import { ACCENTS, saveSettings, type Settings } from "../lib/settings";
  import { fileName } from "../lib/format";
  import { store, initStore, showToast, saveShelf, saveShortcuts, dismissToast, holdToast, isPopup, showPeek, react, timerToggle, timerReset, type PopupAction } from "./state.svelte";
  import { initAlerts } from "./alerts";
  import { initUpdates } from "./updates";
  import { initNet, netReset } from "./net.svelte";
  import { rec, initRecording, toggleRecording } from "./recording.svelte";
  import { checkPrayerReminder } from "./prayerState.svelte";
  import { askState } from "./panels/askState.svelte";
  import { startOcr } from "./actions";
  import { Phys } from "./spring.svelte";
  import { MUSIC_LYRICS_W, pageIndex, pageDef, neighbor, visiblePages } from "./pages";
  import Collapsed from "./Collapsed.svelte";
  import Peek from "./Peek.svelte";
  import Toast from "./Toast.svelte";
  import Popup from "./Popup.svelte";
  import Osd from "./Osd.svelte";
  import Header from "./Header.svelte";
  import Dots from "./Dots.svelte";
  import Music from "./panels/Music.svelte";
  import Widgets from "./panels/Widgets.svelte";
  import Ask from "./panels/Ask.svelte";
  import Today from "./panels/Today.svelte";
  import Calendar from "./panels/Calendar.svelte";
  import Prayer from "./panels/Prayer.svelte";
  import Tools from "./panels/Tools.svelte";
  import TimerPage from "./panels/Timer.svelte";
  import Notes from "./panels/Notes.svelte";
  import System from "./panels/System.svelte";
  import Mirror from "./panels/Mirror.svelte";
  import Control from "./panels/Control.svelte";
  import Record from "./panels/Record.svelte";
  import Launch from "./panels/Launch.svelte";
  import { pathName, withShortcuts } from "../lib/shortcuts";
  import { auditLayout } from "./audit";
  import Mascot from "./mascots/Mascot.svelte";

  const WIN_W = 760;
  const WIN_H = 620;
  const IDLE_H = 30;
  const GAP = 10;
  const PEEK = { w: 380, h: 66 };
  const TOAST = { w: 380, h: 64 };
  const OSD = { w: 300, h: 44 };
  const POPUP_W = 420;
  /** Poni yang menyingkir: tinggal garis tipis di tepi atas. */
  const TUCKED = { w: 64, h: 5 };

  let contentH = $state(180);
  let popupH = $state(96);
  // Pusat poni di dalam jendela. Bergeser bila poni dipindah ke dekat tepi layar.
  let cx = $state(WIN_W / 2);
  let moving = $state(false);
  let collapsedW = $state(170);
  let ready = $state(false);
  // Latar wallpaper khusus peragaan, supaya rekaman tidak memuat isi layar pengguna.
  let studio = $state(false);
  // Setelah ditutup dengan Esc, jangan buka lagi sampai kursor keluar dari poni.
  let suppressHover = $state(false);

  const lightOn = $derived(isLight(store.settings.appearance));
  $effect(() => applyFont(store.settings.font));
  $effect(() => setLang(store.settings.language));
  const popup = $derived(store.toast && isPopup(store.toast) ? store.toast : null);
  const hideAway = $derived(
    store.settings.autoHide === "always" || (store.settings.autoHide === "covered" && store.covered),
  );
  const mode = $derived(
    store.open ? "open" : store.osd ? "osd" : popup ? "popup" : store.toast ? "toast" : store.peek && !hideAway ? "peek" : "idle",
  );
  const tucked = $derived(hideAway && mode === "idle" && !store.hovered && !moving);
  const askMode = $derived(mode === "open" && store.panel === "ask");
  const touched = $derived(mode === "idle" && store.hovered && !suppressHover);
  // Poni kecil tidak terlihat bila menyingkir atau sedang menampilkan hal lain.
  const miniOff = $derived(mode !== "idle" || tucked);

  const pageW = $derived.by(() => {
    if (store.panel === "music" && store.lyricsSide && store.hasLyrics) return MUSIC_LYRICS_W;
    return pageDef(store.panel).w;
  });
  const page = $derived(pageDef(store.panel));

  // Halaman yang disembunyikan di Pengaturan tidak boleh tetap terbuka.
  $effect(() => {
    const list = visiblePages(store.settings.hiddenPages);
    if (!list.some((p) => p.id === store.panel)) store.panel = "music";
  });

  const size = $derived.by(() => {
    if (mode === "open") return { w: pageW, h: Math.min(WIN_H - GAP - 30, Math.max(askMode ? 52 : 120, Math.ceil(contentH))) };
    if (mode === "osd") return OSD;
    if (mode === "popup") return { w: POPUP_W, h: Math.ceil(popupH) };
    if (mode === "toast") return TOAST;
    if (mode === "peek") return PEEK;
    if (tucked) return TUCKED;
    const w = Math.round(collapsedW);
    return touched ? { w: w + 14, h: IDLE_H + 4 } : { w, h: IDLE_H };
  });

  // Pegas: sedikit memantul, seperti benda kenyal yang ditarik ke bentuk barunya.
  const W = new Phys(150, 230, 19, 0.05);
  const H = new Phys(0, 230, 19, 0.05);
  const DET = new Phys(0, 170, 15.5, 0.002);
  const THINK = new Phys(0, 90, 19, 0.002);
  const AMB = new Phys(0, 60, 15, 0.002);

  $effect(() => {
    const t = size;
    const det = askMode ? 1 : 0;
    if (!ready) return;
    if (store.calm) {
      W.snap(t.w);
      H.snap(t.h);
      DET.snap(det);
      return;
    }
    W.target = t.w;
    H.target = t.h;
    DET.target = det;
  });
  $effect(() => {
    THINK.target = askMode && askState.busy ? 1 : 0;
  });
  $effect(() => {
    const show = mode === "open" && store.panel === "music" && !!store.media?.present && !!store.thumb;
    AMB.target = show ? (store.media?.playing ? 1 : 0.55) : 0;
  });

  // Geometri: bahu cekung di atas, sudut bawah makin bulat seiring poni membesar,
  // dan saat Tanya dibuka poni melepaskan diri menjadi kapsul melayang.
  const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
  const smooth = (x: number) => {
    const c = clamp(x);
    return c * c * (3 - 2 * c);
  };
  /** Pusat poni selebar `w` supaya seluruhnya tetap di dalam jendela. */
  const fit = (w: number) => Math.max(w / 2 + 12, Math.min(WIN_W - w / 2 - 12, cx));

  const geo = $derived.by(() => {
    const w = Math.max(1, Math.min(WIN_W - 40, W.x));
    const h = Math.max(0.01, Math.min(WIN_H - GAP - 4, H.x));
    const t = clamp((h - IDLE_H) / 110);
    const d = clamp(DET.x, 0, 1.2);
    const q = smooth(clamp((d - 0.35) / 0.65)) + Math.max(0, d - 1);
    let r = Math.min(13 + 17 * t, h / 2, w / 2);
    r += (Math.min(h / 2, 24, w / 2) - r) * clamp(d);
    const ear = Math.max(0, Math.min(9 + 11 * t, h - r)) * (1 - clamp(d * 2.2));
    const rt = Math.min(r, h / 2) * clamp(q);
    const dy = GAP * q;
    const mid = fit(w);
    const x0 = mid - w / 2;
    const x1 = mid + w / 2;
    let path: string;
    if (rt > 0.01) {
      path =
        `M${x0 + rt} ${dy}H${x1 - rt}A${rt} ${rt} 0 0 1 ${x1} ${dy + rt}` +
        `V${dy + h - r}A${r} ${r} 0 0 1 ${x1 - r} ${dy + h}H${x0 + r}A${r} ${r} 0 0 1 ${x0} ${dy + h - r}` +
        `V${dy + rt}A${rt} ${rt} 0 0 1 ${x0 + rt} ${dy}Z`;
    } else {
      const e = Math.max(0.01, ear);
      path =
        `M${x0 - e} 0H${x1 + e}A${e} ${e} 0 0 0 ${x1} ${e}` +
        `V${h - r}A${r} ${r} 0 0 1 ${x1 - r} ${h}H${x0 + r}A${r} ${r} 0 0 1 ${x0} ${h - r}` +
        `V${e}A${e} ${e} 0 0 0 ${x0 - e} 0Z`;
    }
    return { w, h, r, rt, dy, x0, mid, path };
  });

  // Maskot bergantung di tepi bawah poni, di bagian datar sebelah kanan.
  const mascotKind = $derived(store.settings.mascot === "eyes" || store.settings.mascot === "none" ? null : store.settings.mascot);
  const anchorX = $derived(geo.mid + geo.w / 2 - Math.max(geo.r, 12) - 26);
  const anchorY = $derived(geo.dy + geo.h - 1);

  // Area sentuh mengikuti bentuk tujuan, bukan bentuk yang sedang beranimasi.
  $effect(() => {
    const t = size;
    const dy = askMode ? GAP : 0;
    // Saat menyingkir, daerah pemunculnya tetap selebar poni kecil agar mudah dituju.
    const w = mode === "idle" ? Math.max(t.w, collapsedW + 14) : t.w;
    invoke("set_hit_rect", { rect: { x: fit(w) - w / 2, y: 0, w, h: t.h + dy }, tucked }).catch(() => {});
  });

  const accent = $derived(store.settings.theme === "artwork" ? "var(--art-1)" : ACCENTS[store.settings.accent].color);
  const accentInk = $derived(
    store.settings.theme !== "artwork" && (store.settings.accent === "yellow" || store.settings.accent === "graphite") ? "#1c1c1e" : "#fff",
  );

  // Arah geser antarhalaman.
  let prevPanel = store.panel;
  let dir = $state(1);
  $effect.pre(() => {
    const p = store.panel;
    const a = pageIndex(prevPanel);
    const b = pageIndex(p);
    if (a !== b) dir = b > a ? 1 : -1;
    prevPanel = p;
  });

  /** Easing pegas: melewati tujuan sedikit lalu mengendap, seperti benda kenyal. */
  const springOut = (t: number) => (t >= 1 ? 1 : 1 - Math.exp(-8.5 * t) * Math.cos(9.5 * t));

  // Hanya opacity dan transform yang dianimasikan: dikerjakan kartu grafis tanpa membebani prosesor utama.
  function pageIn(_n: Element, { d }: { d: number }) {
    if (store.calm) return { duration: 0 };
    return {
      duration: 460,
      delay: 40,
      easing: springOut,
      css: (t: number, u: number) =>
        `opacity:${Math.min(1, t * 2)};transform:translateX(${u * d * 36}px) scale(${0.96 + t * 0.04})`,
    };
  }
  function pageOut(_n: Element) {
    if (store.calm) return { duration: 0 };
    return {
      duration: 130,
      css: (t: number) => `opacity:${t * t};transform:translateX(${(t - 1) * dir * 18}px) scale(${0.985 + t * 0.015})`,
    };
  }

  // Buka saat kursor menyentuh, tutup saat kursor pergi (kecuali sedang dipakai).
  let openTimer: ReturnType<typeof setTimeout> | undefined;
  let closeTimer: ReturnType<typeof setTimeout> | undefined;
  const delays = { fast: 30, normal: 120, slow: 360 } as const;
  const keepOpen = $derived(store.pinned || store.dragging || store.keyboard || store.sliding);
  // Menyentuh popup tidak membuka poni, supaya tombolnya bisa ditekan.
  const overPopup = $derived(!!popup && !store.open);

  $effect(() => {
    if (!store.hovered) suppressHover = false;
  });

  $effect(() => {
    const want = (store.hovered && !suppressHover && !overPopup) || keepOpen;
    const isOpen = store.open;
    clearTimeout(openTimer);
    clearTimeout(closeTimer);
    if (moving) return;
    if (want && !isOpen) {
      // Poni yang menyingkir sudah menunggu kursor ditahan, jadi langsung dibuka.
      const delay = keepOpen ? 0 : delays[hideAway ? "fast" : store.settings.hoverDelay];
      openTimer = setTimeout(() => (store.open = true), delay);
    } else if (!want && isOpen) {
      closeTimer = setTimeout(close, 300);
    }
  });

  // File sedang diseret keluar: menciut supaya tujuannya terlihat.
  $effect(() => {
    if (!store.draggingOut) return;
    untrack(() => {
      store.pinned = false;
      suppressHover = true;
      close();
    });
  });

  // Popup tidak hilang selama kursor ada di atasnya.
  const held = $derived(mode === "popup" && store.hovered);
  let wasHeld = false;
  $effect(() => {
    const h = held;
    if (h === wasHeld) return;
    wasHeld = h;
    untrack(() => holdToast(h));
  });

  /** Setelah popup ditutup, poni jangan langsung terbuka karena kursor masih di situ. */
  function closePopup() {
    if (!store.open && store.hovered) suppressHover = true;
    dismissToast();
  }
  function runAction(a: PopupAction) {
    a.run();
    closePopup();
  }

  $effect(() => {
    const enabled = store.settings.winNotifications;
    if (ready) invoke("set_notifications", { enabled }).catch(() => {});
  });
  $effect(() => {
    const enabled = store.settings.downloadAlerts;
    if (ready) invoke("set_download_alerts", { enabled }).catch(() => {});
  });
  $effect(() => {
    const enabled = store.settings.netAlerts;
    if (!ready) return;
    invoke("set_net_watch", { enabled }).catch(() => {});
    if (!enabled) untrack(netReset);
  });

  async function recordHotkey() {
    const was = rec.active;
    await toggleRecording();
    if (!was && rec.active && !(store.open && store.panel === "record")) {
      showToast({ icon: "check", title: tr("Mulai merekam"), body: tr("Tekan tombol yang sama untuk berhenti."), tone: "green" }, 2600);
    }
  }

  function close() {
    store.open = false;
    store.keyboard = false;
    const a = document.activeElement;
    if (a instanceof HTMLElement) a.blur();
    invoke("release_focus").catch(() => {});
  }

  // Panah keyboard memindah halaman selama poni terbuka, meski jendela lain yang sedang difokus.
  const navKeys = $derived(mode === "open" && !store.keyboard && !store.focused);
  $effect(() => {
    invoke("set_nav_keys", { on: navKeys }).catch(() => {});
  });

  // Pindah ke Tanya (geser, panah, atau titik) langsung siap diketik, tanpa perlu diklik dulu.
  let lastPanel = store.panel;
  $effect(() => {
    const p = store.panel;
    const open = mode === "open";
    untrack(() => {
      if (open && p === "ask" && lastPanel !== "ask") {
        invoke("focus_notch")
          .then(() => tick())
          .then(() => window.dispatchEvent(new CustomEvent("cilukba:focus-ask")))
          .catch(() => {});
      }
      // Membuka poni lewat hover tidak merebut fokus; hanya berpindah ke Tanya yang melakukannya.
      lastPanel = p;
    });
  });

  function go(d: 1 | -1) {
    store.panel = neighbor(store.panel, d, store.settings.hiddenPages);
  }

  const isField = (t: EventTarget | null) =>
    t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement || t instanceof HTMLSelectElement;

  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape" && store.open) {
      e.preventDefault();
      store.pinned = false;
      if (store.hovered) suppressHover = true;
      close();
      return;
    }
    if (!store.open) return;
    const arrow = e.key === "ArrowRight" || e.key === "ArrowLeft";
    // Di kotak ketik yang masih kosong, panah tetap memindah halaman.
    const emptyText = (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) && e.target.value === "";
    if (isField(e.target) && !(arrow && emptyText)) return;
    if (arrow) {
      e.preventDefault();
      go(e.key === "ArrowRight" ? 1 : -1);
    } else if (/^[1-9]$/.test(e.key) && !e.ctrlKey && !e.altKey && !e.metaKey) {
      // Angka 1–9 langsung melompat ke halaman ke-n.
      const list = visiblePages(store.settings.hiddenPages);
      const p = list[Number(e.key) - 1];
      if (p) {
        e.preventDefault();
        store.panel = p.id;
      }
    }
  }

  // Geser dua jari di touchpad (atau putar roda mouse) di atas poni untuk pindah halaman.
  // Satu geseran = satu halaman, sepanjang apa pun sisa luncurannya.
  const SWIPE = 40;
  let swipeSum = 0;
  let swipeDone = 0; // arah yang sudah dipindah pada geseran ini
  let lastWheel = 0;

  // Halaman ikut tergeser mengikuti jari di touchpad, lalu melenting kembali saat dilepas.
  let swipeEl: HTMLElement | undefined = $state();
  let settleT: ReturnType<typeof setTimeout> | undefined;
  function follow(x: number) {
    if (!swipeEl || store.calm) return;
    swipeEl.style.transition = "none";
    swipeEl.style.translate = `${x}px 0`;
    swipeEl.style.opacity = String(1 - Math.min(1, Math.abs(x) / 20) * 0.14);
    clearTimeout(settleT);
    settleT = setTimeout(settle, 150);
  }
  function settle() {
    clearTimeout(settleT);
    if (!swipeEl) return;
    swipeEl.style.transition = "translate 0.55s var(--spring), opacity 0.3s ease";
    swipeEl.style.translate = "0 0";
    swipeEl.style.opacity = "1";
  }

  /** Apakah di bawah kursor ada daftar yang bisa digulir ke arah itu. */
  function scrollsInside(target: EventTarget | null, sideways: boolean) {
    for (let el = target instanceof Element ? target : null; el && !el.classList.contains("notch"); el = el.parentElement) {
      if (sideways) {
        if (el.scrollWidth > el.clientWidth + 2 && /auto|scroll/.test(getComputedStyle(el).overflowX)) return true;
      } else if (el.matches(".scroll, .lines, textarea") && el.scrollHeight > el.clientHeight + 2) return true;
    }
    return false;
  }

  function onWheel(e: WheelEvent) {
    if (!store.open || askMode || e.ctrlKey) return;
    const sideways = Math.abs(e.deltaX) > Math.abs(e.deltaY);
    if (scrollsInside(e.target, sideways)) return;
    // deltaMode 1 berarti hitungan baris (sebagian mouse), jadikan piksel.
    const delta = (sideways ? e.deltaX : e.deltaY) * (e.deltaMode === 1 ? 40 : 1);
    if (!delta) return;
    // Jeda sebentar berarti geseran baru. Dipakai waktu kejadian, bukan pewaktu,
    // supaya animasi yang berat tidak memecah satu geseran jadi dua.
    if (e.timeStamp - lastWheel > 160) swipeSum = swipeDone = 0;
    lastWheel = e.timeStamp;
    const way = delta > 0 ? 1 : -1;
    if (way === swipeDone) {
      swipeSum = 0;
      return;
    }
    if (Math.sign(swipeSum) !== way) swipeSum = 0;
    swipeSum += delta;
    if (Math.abs(swipeSum) < SWIPE) {
      follow(-swipeSum * 0.5);
      return;
    }
    swipeSum = 0;
    swipeDone = way;
    settle();
    go(way);
  }

  // Sorot lembut mengikuti kursor di atas panel yang terbuka. Hanya bergerak saat kursor bergerak.
  let notchEl: HTMLDivElement | undefined = $state();
  let spotEl: HTMLDivElement | undefined = $state();
  let spotBox: DOMRect | undefined;
  let spotBoxAt = 0;
  let spotRaf = 0;
  let spotX = 0;
  let spotY = 0;
  function onSpot(e: PointerEvent) {
    if (mode !== "open" || askMode || e.pointerType === "touch" || store.calm || !notchEl) return;
    // Letak poni diukur ulang paling sering tiap 0,3 detik; mengukurnya memaksa tata letak dihitung.
    if (!spotBox || e.timeStamp - spotBoxAt > 300) {
      spotBox = notchEl.getBoundingClientRect();
      spotBoxAt = e.timeStamp;
    }
    spotX = e.clientX - spotBox.left;
    spotY = e.clientY - spotBox.top;
    if (!spotRaf) {
      spotRaf = requestAnimationFrame(() => {
        spotRaf = 0;
        if (spotEl) spotEl.style.transform = `translate3d(${spotX - 120}px, ${spotY - 120}px, 0)`;
      });
    }
  }

  function onFocusIn(e: FocusEvent) {
    if (isField(e.target)) store.keyboard = true;
  }
  function onFocusOut(e: FocusEvent) {
    if (!isField(e.relatedTarget)) store.keyboard = false;
  }
  function onPointerDown(e: PointerEvent) {
    if (isField(e.target)) invoke("focus_notch").catch(() => {});
    wasMoved = false;
    press = e.button === 0 && grabbable(e.target) ? e.screenX : null;
  }

  // Tahan bagian atas poni lalu geser untuk memindahkannya ke kiri atau kanan.
  let press: number | null = null;
  let wasMoved = false; // klik di akhir geseran diabaikan

  function grabbable(t: EventTarget | null) {
    if (!(t instanceof Element) || askMode || isField(t)) return false;
    if (mode === "idle") return true;
    return mode === "open" && !!t.closest(".hdr-wrap") && !t.closest(".hbtn");
  }
  function onDragMove(e: PointerEvent) {
    if (press === null) return;
    if (!(e.buttons & 1)) {
      press = null;
    } else if (Math.abs(e.screenX - press) > 6) {
      press = null;
      moving = wasMoved = true;
      invoke("drag_notch").catch(() => (moving = false));
    }
  }
  function swallowClick(e: MouseEvent) {
    if (!wasMoved) return;
    wasMoved = false;
    e.stopPropagation();
    e.preventDefault();
  }
  function placeNotch(pos: number) {
    store.settings = { ...store.settings, notchPos: pos };
    saveSettings($state.snapshot(store.settings) as Settings).catch(() => {});
  }
  /** Klik dua kali di bagian atas poni: kembali ke tengah. */
  function recenter(e: MouseEvent) {
    if (e.target instanceof Element && !e.target.closest("button")) placeNotch(0.5);
  }

  $effect(() => {
    const pos = store.settings.notchPos;
    if (!ready) return;
    invoke<number | null>("set_notch_position", { pos })
      .then((v) => typeof v === "number" && (cx = v))
      .catch(() => {});
  });

  /** Peragaan otomatis untuk memeriksa animasi (hanya versi pengembangan). */
  let demoAlive = true;
  async function runDemo() {
    // Berhenti bila komponen dimuat ulang, supaya tidak ada dua peragaan berjalan bersamaan.
    const wait = (ms: number) =>
      new Promise((r, reject) => setTimeout(() => (demoAlive ? r(null) : reject(new Error("demo selesai"))), ms));
    // Lagu contoh agar tampilan musik dan lirik bisa diperiksa tanpa pemutar.
    const art =
      "data:image/svg+xml," +
      encodeURIComponent(
        '<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ff7a59"/><stop offset="1" stop-color="#7b2ff7"/></linearGradient></defs><rect width="120" height="120" fill="url(#g)"/><circle cx="84" cy="38" r="18" fill="#ffd27a"/></svg>',
      );
    const lines = ["Angin sore menyapa jendela", "Lampu kota mulai menyala", "Langkah pelan menuju rumah", "Cerita hari ini selesai", "Esok kita mulai lagi", "Di bawah langit yang sama"];
    store.media = { present: true, key: "demo", title: "Langit Sore", artist: "Contoh Cilukba", album: "", app: "Spotify", playing: true, positionMs: 3000, durationMs: 214000, updatedMs: Date.now(), canNext: true, canPrev: true, canSeek: true };
    store.thumb = art;
    store.thumbKey = "demo";
    document.documentElement.style.setProperty("--art-1", "#ff7a59");
    document.documentElement.style.setProperty("--art-2", "#7b2ff7");
    store.lyrics = { synced: lines.map((text, i) => ({ t: i * 2500, text })), plain: [], instrumental: false };
    store.lyricsKey = "demo";
    store.lyricsStatus = "ok";
    await wait(1500);
    for (;;) {
      // Peragaan 1.4: gaya mata dan emosi di poni tertutup, lalu mode terang dan bahasa Inggris.
      const base = { ...store.settings };
      const log = (m: string) => invoke("log_js", { message: `${Date.now()} ${m}` }).catch(() => {});
      if (store.media) store.media = { ...store.media, playing: false, updatedMs: Date.now() };
      store.settings = { ...base, mascot: "eyes" };
      for (const e of ["pill", "round", "anime", "dot", "line"] as const) {
        store.settings = { ...store.settings, eyeStyle: e };
        log(`mata ${e}`);
        await wait(1400);
        for (const k of ["angry", "dizzy", "sad", "confused"] as const) {
          react(k, 1300);
          log(`mata ${e} ${k}`);
          await wait(1400);
        }
      }
      store.settings = { ...store.settings, eyeStyle: base.eyeStyle, appearance: "light", language: "en" };
      store.hovered = true;
      for (const p of ["widgets", "today", "timer", "notes", "calendar", "prayer", "system", "tools", "ask"] as const) {
        store.panel = p;
        await wait(1700);
        log(`terang ${p}`);
        for (const m of auditLayout(p)) log(`audit-en ${m}`);
      }
      store.panel = "music";
      if (store.media) store.media = { ...store.media, playing: true, updatedMs: Date.now() };
      await wait(1700);
      log("terang music");
      store.hovered = false;
      store.settings = { ...store.settings, appearance: base.appearance, language: base.language };
      await wait(1200);
      // Giliran maskot: diam, poni terbuka (maskot ikut turun dan berayun), lalu tertutup lagi.
      for (const k of ["spider", "cat", "bat", "robot", "ghost"] as const) {
        store.settings = { ...store.settings, mascot: k };
        await wait(2600);
        invoke("log_js", { message: `maskot ${k}` }).catch(() => {});
        // Uji sentuhan: klik (menyapa), lalu tarik ke kiri bawah dan lepas (berayun).
        const hit = document.querySelector<HTMLElement>(".mascot .hit");
        if (hit) {
          const r = hit.getBoundingClientRect();
          const cx = r.left + r.width / 2;
          const cy = r.top + r.height / 2;
          invoke("log_js", { message: `maskot ${k} area ${r.left.toFixed(0)},${r.top.toFixed(0)} ${r.width.toFixed(0)}x${r.height.toFixed(0)}` }).catch(() => {});
          const ev = (type: string, x: number, y: number) =>
            hit.dispatchEvent(new PointerEvent(type, { button: 0, clientX: x, clientY: y, bubbles: true, pointerId: 7 }));
          ev("pointerdown", cx, cy);
          ev("pointerup", cx, cy);
          await wait(1700);
          ev("pointerdown", cx, cy);
          for (let i = 1; i <= 12; i++) {
            ev("pointermove", cx - i * 6, cy + i * 5);
            await wait(30);
          }
          await wait(500);
          ev("pointerup", cx - 72, cy + 60);
          await wait(2200);
        }
        store.hovered = true;
        await wait(1800);
        store.hovered = false;
        await wait(1600);
        react("love", 1500);
        await wait(1600);
      }
      store.settings = { ...store.settings, mascot: "eyes" };
      if (store.media) store.media = { ...store.media, playing: true, positionMs: 0, updatedMs: Date.now() };
      store.hovered = true;
      // Cermin dilewati agar kamera tidak menyala saat peragaan.
      for (const p of ["music", "widgets", "today", "timer", "notes", "calendar", "prayer", "system", "tools", "ask"] as const) {
        store.panel = p;
        if (p === "timer" && !store.timer.running) timerToggle();
        await wait(1600);
        invoke("log_js", { message: `ukuran ${p} ${W.x.toFixed(2)} ${H.x.toFixed(2)} isi ${contentH}` }).catch(() => {});
        for (const m of auditLayout(p)) invoke("log_js", { message: `audit ${m}` }).catch(() => {});
      }
      timerReset();
      store.panel = "music";
      store.lyricsSide = false;
      await wait(1800);
      store.lyricsSide = true;
      await wait(1800);
      invoke("log_js", { message: `ukuran musiklirik ${W.x.toFixed(2)} ${H.x.toFixed(2)}` }).catch(() => {});
      store.hovered = false;
      await wait(1500);
      // Lagu dijeda: poni kecil menampilkan mata dan ekspresinya.
      if (store.media) store.media = { ...store.media, playing: false, updatedMs: Date.now() };
      await wait(2500);
      invoke("log_js", { message: `ukuran mata ${W.x.toFixed(2)} ${H.x.toFixed(2)}` }).catch(() => {});
      for (const k of ["happy", "wink", "love", "surprised"] as const) {
        react(k, 1300);
        await wait(1500);
      }
      await wait(1500);
      if (store.media) store.media = { ...store.media, playing: true, updatedMs: Date.now() };
      showPeek({ key: "demo", title: "Langit Sore", artist: "Contoh Cilukba", app: "Spotify", present: true, playing: true, positionMs: 0, durationMs: 0, updatedMs: Date.now() } as never);
      await wait(2500);
      invoke("log_js", { message: `ukuran peek ${W.x.toFixed(2)} ${H.x.toFixed(2)}` }).catch(() => {});
      await wait(2000);
      showToast({ icon: "check", title: tr("Ditambahkan ke Shelf"), body: "laporan.pdf", tone: "green" }, 2600);
      await wait(4000);
    }
  }

  onMount(() => {
    const offs: (() => void)[] = [];
    (async () => {
      await initStore();
      const demo = await invoke<boolean>("demo_mode").catch(() => false);
      offs.push(
        await listen<boolean>("pointer", (e) => {
          if (!demo) store.hovered = e.payload;
        }),
      );
      // Laptop sibuk atau Penghemat Baterai menyala: gerakan dikurangi sampai keadaannya reda.
      offs.push(await listen<boolean>("eco", (e) => (store.eco = e.payload)));
      store.eco = await invoke<boolean>("eco_state").catch(() => false);
      offs.push(
        await listen<number>("notch-cx", (e) => (cx = e.payload)),
        await listen<boolean>("covered", (e) => {
          if (!demo) store.covered = e.payload;
        }),
        await listen<number>("notch-dragged", (e) => {
          moving = false;
          placeNotch(e.payload);
        }),
      );
      offs.push(await listen("file-drag-end", () => (store.draggingOut = false)));
      offs.push(
        await listen<string>("hotkey", async (e) => {
          if (e.payload === "prev" || e.payload === "next") {
            if (store.open) go(e.payload === "next" ? 1 : -1);
          } else if (e.payload === "ask") {
            store.panel = "ask";
            store.open = true;
            store.keyboard = true;
            await tick();
            window.dispatchEvent(new CustomEvent("cilukba:focus-ask"));
          } else if (e.payload === "ocr") {
            startOcr();
          } else if (e.payload === "translate") {
            startOcr("translate");
          } else if (e.payload === "record") {
            recordHotkey();
          }
        }),
      );
      offs.push(
        await getCurrentWindow().onFocusChanged(({ payload }) => {
          store.focused = payload;
          if (!payload) store.keyboard = false;
        }),
      );
      offs.push(
        await listen<{ type: "enter" | "leave" | "drop"; paths?: string[] }>("file-drag", (ev) => {
          const p = ev.payload;
          // Seretan dari Shelf sendiri yang melintasi poni diabaikan.
          if (store.draggingOut) return;
          // Di halaman Tombol cepat file menjadi tombol; selain itu masuk Shelf.
          const toButtons = store.open && store.panel === "launch";
          if (p.type === "enter") {
            store.dragging = true;
            if (!toButtons) {
              store.panel = "tools";
              window.dispatchEvent(new CustomEvent("cilukba:tools-tab", { detail: "shelf" }));
            }
          } else if (p.type === "drop" && toButtons) {
            store.dragging = false;
            store.shortcuts = withShortcuts(store.shortcuts, (p.paths ?? []).map((target) => ({ name: pathName(target), target })));
            saveShortcuts();
          } else if (p.type === "drop") {
            store.dragging = false;
            const fresh = (p.paths ?? []).filter((x) => !store.shelf.some((s) => s.path === x));
            if (fresh.length) {
              store.shelf = [...fresh.map((path) => ({ path, added: Date.now() })), ...store.shelf].slice(0, 40);
              saveShelf();
              showToast(
                {
                  icon: "check",
                  title: fresh.length === 1 ? tr("Ditambahkan ke Shelf") : tr("{n} file ditambahkan ke Shelf", { n: fresh.length }),
                  body: fresh.length === 1 ? fileName(fresh[0]) : undefined,
                  tone: "green",
                },
                2600,
              );
            }
          } else if (p.type === "leave") {
            store.dragging = false;
          }
        }),
      );
      const reminder = setInterval(checkPrayerReminder, 15_000);
      offs.push(() => clearInterval(reminder));
      offs.push(await initAlerts(), await initRecording(), await initNet());
      if (!demo) offs.push(initUpdates());
      await document.fonts.ready;
      ready = true;
      await tick();
      requestAnimationFrame(() => invoke("notch_ready").catch(() => {}));
      if (demo) {
        studio = true;
        runDemo().catch(() => {});
      }
    })();
    return () => {
      demoAlive = false;
      offs.forEach((f) => f());
    };
  });
</script>

<svelte:window onkeydown={onKey} onpointermove={onDragMove} onpointerup={() => (press = null)} />

<div
  class="notch-root"
  class:reduce-motion={store.calm}
  data-theme={store.settings.theme}
  data-mode={lightOn && mode !== "idle" ? "light" : "dark"}
  style:--accent={accent}
  style:--accent-ink={accentInk}
>
  {#if studio}<div class="studio" aria-hidden="true"></div>{/if}

  {#if ready && mascotKind}
    <div class="mascot-wrap" class:away={tucked}>
      {#key mascotKind}
        <Mascot kind={mascotKind} ax={anchorX} ay={anchorY} winW={WIN_W} winH={WIN_H} paused={tucked} />
      {/key}
    </div>
  {/if}

  <!-- Bayangan poni: kotak bersudut sama. Jauh lebih ringan daripada filter bayangan pada gambar SVG. -->
  <div
    class="drop"
    class:lifted={mode !== "idle"}
    aria-hidden="true"
    style:left="{geo.x0}px"
    style:top="{geo.dy}px"
    style:width="{geo.w}px"
    style:height="{geo.h}px"
    style:border-radius="{geo.rt}px {geo.rt}px {geo.r}px {geo.r}px"
  ></div>

  <svg class="shape" class:recording={tucked && rec.active} width={WIN_W} height={WIN_H} viewBox="0 0 {WIN_W} {WIN_H}" aria-hidden="true">
    <defs>
      <linearGradient id="rimGrad" x1="0" x2="1" y1="0" y2="0">
        <stop offset="0" stop-color="#19b8ff" />
        <stop offset="0.5" stop-color="#5b6cff" />
        <stop offset="1" stop-color="#9a5bff" />
      </linearGradient>
    </defs>
    <path class="body-path" d={geo.path} />
    {#if THINK.x > 0.01}
      <path class="rim" d={geo.path} stroke="url(#rimGrad)" style:opacity={THINK.x} />
    {/if}
  </svg>

  <div
    bind:this={notchEl}
    class="notch"
    class:ready
    class:open={mode === "open"}
    class:ask={askMode}
    class:moving
    role="presentation"
    style:left="{geo.x0}px"
    style:top="{geo.dy}px"
    style:width="{geo.w}px"
    style:height="{geo.h}px"
    style:border-radius="{geo.rt}px {geo.rt}px {geo.r}px {geo.r}px"
    onfocusin={onFocusIn}
    onfocusout={onFocusOut}
    onpointerdown={onPointerDown}
    onclickcapture={swallowClick}
    onwheel={onWheel}
    onpointermove={onSpot}
  >
    <!-- Cahaya warna sampul yang naik dari bawah saat lagu diputar. Tidak dibuat bila tidak terlihat. -->
    {#if AMB.x > 0.01}<div class="ambient" style:opacity={AMB.x * 0.9}></div>{/if}
    <!-- Cahaya biru-ungu yang mengalir saat Tanya sedang berpikir. Hanya ada selama berpikir. -->
    {#if THINK.x > 0.01}<div class="think" style:opacity={THINK.x}><i></i></div>{/if}
    <div class="glow" aria-hidden="true"></div>
    <!-- Warna khas tiap halaman berpendar lembut dari sudut. Pergantian warna berupa lebur antar dua lapisan (hanya opacity). -->
    {#if mode === "open" && !askMode && store.panel !== "music"}
      {#key page.hue}
        <div class="pageglow" style:--page={page.hue} transition:fade|global={{ duration: 500 }}></div>
      {/key}
    {/if}
    <div class="spot" bind:this={spotEl} aria-hidden="true"></div>

    <div class="layer mini" class:show={mode === "idle" && !tucked}>
      <Collapsed bind:width={collapsedW} touched={touched} off={miniOff} />
    </div>

    <div class="layer peek-layer" class:show={mode === "peek"}>
      {#if store.peek}<Peek />{/if}
    </div>

    <div class="layer toast-layer" class:show={mode === "toast"}>
      {#if store.toast && mode === "toast"}<Toast t={store.toast} />{/if}
    </div>

    <div class="layer popup-layer" class:show={mode === "popup"} inert={mode !== "popup"}>
      {#if popup && !store.open}
        {#key popup.id}
          <div bind:clientHeight={popupH}>
            <Popup t={popup} ondismiss={closePopup} onaction={runAction} />
          </div>
        {/key}
      {/if}
    </div>

    <div class="layer osd-layer" class:show={mode === "osd"}>
      {#if store.osd}<Osd o={store.osd} />{/if}
    </div>

    <div class="layer full" class:show={mode === "open"} inert={mode !== "open"}>
      <div class="inner" style:width="{pageW}px" bind:clientHeight={contentH}>
        {#if !askMode}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="hdr-wrap" ondblclick={recenter}><Header title={tr(page.title)} hue={page.hue} icon={page.icon} compact={pageW < 480} live={mode === "open"} /></div>
        {/if}

        <section class="pages">
          <div class="swipe" bind:this={swipeEl}>
            {#key store.panel}
              <div class="page" in:pageIn={{ d: dir }} out:pageOut>
                {#if store.panel === "music"}
                  <Music />
                {:else if store.panel === "widgets"}
                  <Widgets />
                {:else if store.panel === "ask"}
                  <Ask />
                {:else if store.panel === "today"}
                  <Today />
                {:else if store.panel === "calendar"}
                  <Calendar />
                {:else if store.panel === "prayer"}
                  <Prayer />
                {:else if store.panel === "timer"}
                  <TimerPage />
                {:else if store.panel === "notes"}
                  <Notes />
                {:else if store.panel === "system"}
                  <System />
                {:else if store.panel === "mirror"}
                  <Mirror />
                {:else if store.panel === "control"}
                  <Control />
                {:else if store.panel === "record"}
                  <Record />
                {:else if store.panel === "launch"}
                  <Launch />
                {:else}
                  <Tools />
                {/if}
              </div>
            {/key}
          </div>
        </section>

        {#if store.toast && mode === "open"}
          <div class="inline-toast" class:card={!!popup} transition:fly={{ y: 8, duration: 220 }}>
            {#if popup}
              <Popup t={popup} ondismiss={closePopup} onaction={runAction} />
            {:else}
              <Toast t={store.toast} compact ondismiss={dismissToast} />
            {/if}
          </div>
        {/if}

        <div class="dots-wrap"><Dots ongo={go} /></div>
      </div>

    </div>
  </div>
</div>

<style>
  .notch-root {
    position: fixed;
    inset: 0;
    pointer-events: none;
  }

  .mascot-wrap {
    transition:
      opacity 0.25s ease,
      visibility 0.25s;
  }
  .mascot-wrap.away {
    opacity: 0;
    visibility: hidden;
  }

  .studio {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(60% 70% at 15% 20%, #ff9a6b 0%, transparent 60%),
      radial-gradient(55% 60% at 85% 25%, #8a6dff 0%, transparent 60%),
      radial-gradient(70% 60% at 50% 100%, #2f7cff 0%, transparent 65%),
      linear-gradient(160deg, #3b2a6e, #1d2a5c);
  }

  /* Bayangan: kotak yang mengikuti bentuk poni, muncul perlahan saat poni terbuka. */
  .drop {
    position: absolute;
    pointer-events: none;
    opacity: 0;
    box-shadow: 0 14px 22px rgba(0, 0, 0, 0.45);
    transition: opacity 0.5s ease;
  }
  .drop.lifted {
    opacity: 1;
  }
  :global(.notch-root[data-mode="light"]) .drop {
    box-shadow:
      0 12px 24px rgba(0, 0, 0, 0.22),
      0 0 0 0.5px rgba(0, 0, 0, 0.3);
  }

  /* Bentuk poni digambar sebagai satu lekukan hitam. */
  .shape {
    position: absolute;
    inset: 0;
    overflow: visible;
    pointer-events: none;
  }
  .body-path {
    fill: var(--body);
    transition: fill 0.3s ease;
  }
  /* Sedang merekam walau poni menyingkir. */
  .recording .body-path {
    fill: var(--red);
  }
  .rim {
    fill: none;
    stroke-width: 1.4;
    animation: rim-spin 2.4s linear infinite;
    stroke-dasharray: 60 22;
  }
  @keyframes rim-spin {
    to {
      stroke-dashoffset: -164;
    }
  }

  /* Wadah isi, berbentuk sama dengan poni (tanpa bahu). */
  .notch {
    position: absolute;
    overflow: hidden;
    pointer-events: auto;
    color: var(--text);
    opacity: 0;
    transition: opacity 0.35s ease;
  }
  .notch.ready {
    opacity: 1;
  }
  .notch.moving,
  .notch.moving :global(*) {
    cursor: grabbing;
  }

  .ambient {
    position: absolute;
    left: -10%;
    right: -10%;
    bottom: -40%;
    height: 90%;
    pointer-events: none;
    background:
      radial-gradient(50% 60% at 30% 70%, color-mix(in srgb, var(--art-1) 80%, transparent), transparent 70%),
      radial-gradient(50% 60% at 75% 75%, color-mix(in srgb, var(--art-2) 70%, transparent), transparent 70%);
  }
  /* Cahaya mengalir: gradien yang lebarnya empat kali poni digeser dengan transform (dikerjakan kartu grafis). */
  .think {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 46px;
    overflow: hidden;
    pointer-events: none;
    mask-image: linear-gradient(to top, #000 0%, rgba(0, 0, 0, 0.45) 35%, transparent 100%);
  }
  .think i {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 400%;
    background: linear-gradient(
      90deg,
      #19b8ff,
      #2d5bff 17.5%,
      #7b4bff 35%,
      #19b8ff 50%,
      #2d5bff 67.5%,
      #7b4bff 85%,
      #19b8ff
    );
    animation: think-flow 3s linear infinite;
    will-change: transform;
  }
  @keyframes think-flow {
    to {
      transform: translateX(-50%);
    }
  }

  /* Sorot kursor di atas panel terbuka. */
  .spot {
    position: absolute;
    left: 0;
    top: 0;
    width: 240px;
    height: 240px;
    pointer-events: none;
    opacity: 0;
    transform: translate3d(-9999px, 0, 0);
    background: radial-gradient(closest-side, rgb(var(--ink) / 0.075), transparent);
    transition: opacity 0.4s ease;
  }
  .notch.open:not(.ask):hover .spot {
    opacity: 1;
  }

  .pageglow {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background:
      radial-gradient(70% 55% at 0% 0%, color-mix(in srgb, var(--page) 26%, transparent), transparent 70%),
      radial-gradient(60% 70% at 100% 115%, color-mix(in srgb, var(--page) 22%, transparent), transparent 70%);
  }
  .glow {
    position: absolute;
    inset: 0;
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.6s ease;
    background:
      radial-gradient(120% 90% at 0% 0%, color-mix(in srgb, var(--art-1) 30%, transparent), transparent 60%),
      radial-gradient(110% 100% at 100% 100%, color-mix(in srgb, var(--art-2) 24%, transparent), transparent 62%);
  }
  :global(.notch-root[data-theme="artwork"]) .open .glow {
    opacity: 1;
  }

  /* Lapisan isi: keluar cepat, masuk sedikit tertunda supaya badan poni bergerak lebih dulu. */
  .layer {
    position: absolute;
    top: 0;
    left: 50%;
    opacity: 0;
    pointer-events: none;
    transform: translateX(-50%) scale(0.92);
    transition:
      opacity 0.12s ease,
      transform 0.25s ease;
  }
  .layer.show {
    opacity: 1;
    pointer-events: auto;
    transform: translateX(-50%);
    transition:
      opacity 0.3s ease 0.1s,
      transform 0.6s var(--spring) 0.06s;
  }
  .layer.mini {
    width: 100%;
    height: 34px;
    top: 0;
    transform: translateX(-50%) scale(1.15);
  }
  .layer.mini.show {
    transform: translateX(-50%);
  }
  .layer.peek-layer {
    width: 380px;
    height: 66px;
  }
  .layer.toast-layer {
    width: 380px;
    height: 64px;
  }
  .layer.popup-layer {
    width: 420px;
  }
  .layer.osd-layer {
    width: 300px;
    height: 44px;
  }

  /* Panel terbuka: kepala, isi, lalu titik halaman muncul berurutan. */
  .layer.full {
    transform: translateX(-50%);
    transition: opacity 0.1s ease;
  }
  .layer.full.show {
    transition: opacity 0.1s ease;
  }
  .hdr-wrap,
  .pages,
  .dots-wrap {
    opacity: 0;
    transform: translateY(-10px) scale(0.96);
    transition:
      opacity 0.1s ease,
      transform 0.2s ease;
  }
  .show .hdr-wrap,
  .show .pages,
  .show .dots-wrap {
    opacity: 1;
    transform: none;
    transition:
      opacity 0.32s ease 0.07s,
      transform 0.7s var(--spring) 0.05s;
  }
  .show .pages {
    transition-delay: 0.13s, 0.1s;
  }
  .show .dots-wrap {
    transition-delay: 0.2s, 0.17s;
  }

  .inner {
    position: relative;
    padding-top: 4px;
  }
  .ask .inner {
    padding-top: 0;
  }
  .pages {
    display: grid;
    transform-origin: top center;
  }
  .swipe {
    display: grid;
  }
  .page {
    grid-area: 1 / 1;
    min-width: 0;
  }
  /* Isi tiap halaman muncul berurutan: blok demi blok naik pelan dari bawah. */
  .page > :global(*) > :global(*) {
    animation: rise 0.55s var(--ease-out) backwards;
  }
  .page > :global(*) > :global(*:nth-child(2)) {
    animation-delay: 45ms;
  }
  .page > :global(*) > :global(*:nth-child(3)) {
    animation-delay: 90ms;
  }
  .page > :global(*) > :global(*:nth-child(4)) {
    animation-delay: 130ms;
  }
  .page > :global(*) > :global(*:nth-child(5)) {
    animation-delay: 170ms;
  }
  .page > :global(*) > :global(*:nth-child(n + 6)) {
    animation-delay: 205ms;
  }
  @keyframes rise {
    from {
      opacity: 0;
      translate: 0 9px;
    }
  }
  .dots-wrap {
    padding: 4px 0 8px;
  }

  .inline-toast {
    margin: 8px 14px 0;
  }
  .inline-toast.card {
    border-radius: 14px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
  }
</style>
