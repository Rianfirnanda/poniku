<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import Pin from "@lucide/svelte/icons/pin";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import { invoke, listen, openSettings } from "../lib/api";
  import { ACCENTS } from "../lib/settings";
  import { fileName } from "../lib/format";
  import { store, initStore, showToast, saveShelf, dismissToast } from "./state.svelte";
  import { checkPrayerReminder } from "./prayerState.svelte";
  import { startOcr } from "./actions";
  import Collapsed from "./Collapsed.svelte";
  import Toast from "./Toast.svelte";
  import Tabs from "./Tabs.svelte";
  import Music from "./panels/Music.svelte";
  import Ask from "./panels/Ask.svelte";
  import Today from "./panels/Today.svelte";
  import Calendar from "./panels/Calendar.svelte";
  import Prayer from "./panels/Prayer.svelte";
  import Tools from "./panels/Tools.svelte";

  const WIN_W = 760;
  const OPEN_W = 620;

  let contentH = $state(260);
  let collapsedW = $state(220);
  let ready = $state(false);

  const mode = $derived(store.open ? "open" : store.toast ? "toast" : "idle");
  const size = $derived.by(() => {
    if (mode === "open") return { w: OPEN_W, h: Math.min(580, Math.max(140, Math.ceil(contentH))) };
    if (mode === "toast") return { w: 380, h: 64 };
    return { w: Math.round(collapsedW), h: 34 };
  });
  const accent = $derived(store.settings.theme === "artwork" ? "var(--art-1)" : ACCENTS[store.settings.accent].color);
  const accentInk = $derived(
    store.settings.theme !== "artwork" && (store.settings.accent === "yellow" || store.settings.accent === "graphite") ? "#1c1c1e" : "#fff",
  );

  $effect(() => {
    const { w, h } = size;
    invoke("set_hit_rect", { rect: { x: (WIN_W - w) / 2, y: 0, w, h } }).catch(() => {});
  });

  // Buka saat kursor menyentuh, tutup saat kursor pergi (kecuali sedang dipakai).
  let openTimer: ReturnType<typeof setTimeout> | undefined;
  let closeTimer: ReturnType<typeof setTimeout> | undefined;
  const delays = { fast: 30, normal: 120, slow: 360 } as const;
  const keepOpen = $derived(store.pinned || store.dragging || store.keyboard);

  // Setelah ditutup dengan Esc, jangan buka lagi sampai kursor keluar dari poni.
  let suppressHover = $state(false);
  $effect(() => {
    if (!store.hovered) suppressHover = false;
  });

  $effect(() => {
    const want = (store.hovered && !suppressHover) || keepOpen;
    const isOpen = store.open;
    clearTimeout(openTimer);
    clearTimeout(closeTimer);
    if (want && !isOpen) {
      openTimer = setTimeout(() => (store.open = true), keepOpen ? 0 : delays[store.settings.hoverDelay]);
    } else if (!want && isOpen) {
      closeTimer = setTimeout(close, 260);
    }
  });

  function close() {
    store.open = false;
    store.keyboard = false;
    const a = document.activeElement;
    if (a instanceof HTMLElement) a.blur();
    invoke("release_focus").catch(() => {});
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape" && store.open) {
      e.preventDefault();
      store.pinned = false;
      if (store.hovered) suppressHover = true;
      close();
    }
  }

  function onFocusIn(e: FocusEvent) {
    const t = e.target;
    if (t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement || t instanceof HTMLSelectElement) {
      store.keyboard = true;
    }
  }
  function onFocusOut(e: FocusEvent) {
    const next = e.relatedTarget;
    if (!(next instanceof HTMLInputElement || next instanceof HTMLTextAreaElement || next instanceof HTMLSelectElement)) {
      store.keyboard = false;
    }
  }
  function onPointerDown(e: PointerEvent) {
    const t = e.target;
    if (t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement || t instanceof HTMLSelectElement) {
      invoke("focus_notch").catch(() => {});
    }
  }

  onMount(() => {
    const offs: (() => void)[] = [];
    (async () => {
      await initStore();
      offs.push(await listen<boolean>("pointer", (e) => (store.hovered = e.payload)));
      offs.push(
        await listen<string>("hotkey", async (e) => {
          if (e.payload === "ask") {
            store.panel = "ask";
            store.open = true;
            store.keyboard = true;
            await tick();
            window.dispatchEvent(new CustomEvent("poniku:focus-ask"));
          } else if (e.payload === "ocr") {
            startOcr();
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
        await getCurrentWebview().onDragDropEvent((ev) => {
          const p = ev.payload;
          if (p.type === "enter") {
            store.dragging = true;
            store.panel = "tools";
            window.dispatchEvent(new CustomEvent("poniku:tools-tab", { detail: "shelf" }));
          } else if (p.type === "drop") {
            store.dragging = false;
            const fresh = p.paths.filter((x) => !store.shelf.some((s) => s.path === x));
            if (fresh.length) {
              store.shelf = [...fresh.map((path) => ({ path, added: Date.now() })), ...store.shelf].slice(0, 40);
              saveShelf();
              showToast({
                icon: "check",
                title: fresh.length === 1 ? "Ditambahkan ke Shelf" : `${fresh.length} file ditambahkan ke Shelf`,
                body: fresh.length === 1 ? fileName(fresh[0]) : undefined,
                tone: "green",
              }, 2600);
            }
          } else if (p.type === "leave") {
            store.dragging = false;
          }
        }),
      );
      const reminder = setInterval(checkPrayerReminder, 15_000);
      offs.push(() => clearInterval(reminder));
      await document.fonts.ready;
      ready = true;
      await tick();
      requestAnimationFrame(() => invoke("notch_ready").catch(() => {}));
    })();
    return () => offs.forEach((f) => f());
  });
</script>

<svelte:window onkeydown={onKey} />

<div
  class="notch-root"
  class:reduce-motion={store.settings.reduceMotion}
  data-theme={store.settings.theme}
  style:--accent={accent}
  style:--accent-ink={accentInk}
>
  <div
    class="notch"
    class:open={mode === "open"}
    class:toast={mode === "toast"}
    class:ready
    style:width="{size.w}px"
    style:height="{size.h}px"
    role="presentation"
    onfocusin={onFocusIn}
    onfocusout={onFocusOut}
    onpointerdown={onPointerDown}
  >
    <span class="ear l" aria-hidden="true"></span>
    <span class="ear r" aria-hidden="true"></span>
    <div class="clip">
    <div class="glow" aria-hidden="true"></div>

    <div class="layer mini" class:show={mode === "idle"}>
      <Collapsed bind:width={collapsedW} />
    </div>

    <div class="layer toast-layer" class:show={mode === "toast"}>
      {#if store.toast && mode === "toast"}
        <Toast t={store.toast} />
      {/if}
    </div>

    <div class="layer full" class:show={mode === "open"} inert={mode !== "open"}>
      <div class="inner" style:width="{OPEN_W}px" bind:clientHeight={contentH}>
        <header>
          <Tabs />
          <div class="actions">
            <button
              class="icon-btn"
              class:on={store.pinned}
              title={store.pinned ? "Lepas sematan" : "Sematkan agar tetap terbuka"}
              aria-pressed={store.pinned}
              onclick={() => (store.pinned = !store.pinned)}
            >
              <Pin size={15} strokeWidth={2} />
            </button>
            <button class="icon-btn" title="Pengaturan" onclick={() => openSettings()}>
              <Settings2 size={15} strokeWidth={2} />
            </button>
          </div>
        </header>

        <section class="panel">
          {#key store.panel}
            <div in:fly={{ y: 6, duration: 260, easing: cubicOut }}>
              {#if store.panel === "music"}
                <Music />
              {:else if store.panel === "ask"}
                <Ask />
              {:else if store.panel === "today"}
                <Today />
              {:else if store.panel === "calendar"}
                <Calendar />
              {:else if store.panel === "prayer"}
                <Prayer />
              {:else}
                <Tools />
              {/if}
            </div>
          {/key}
        </section>

        {#if store.toast && mode === "open"}
          <div class="inline-toast" transition:fly={{ y: 8, duration: 220 }}>
            <Toast t={store.toast} compact ondismiss={dismissToast} />
          </div>
        {/if}
      </div>
    </div>
    </div>
  </div>
</div>

<style>
  .notch-root {
    position: fixed;
    inset: 0;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    pointer-events: none;
  }

  .notch {
    --r: 17px;
    --ear: 10px;
    position: relative;
    pointer-events: auto;
    background: var(--surface);
    border-radius: 0 0 var(--r) var(--r);
    box-shadow:
      inset 0 -0.5px 0 var(--surface-edge),
      inset 0.5px 0 0 var(--surface-edge),
      inset -0.5px 0 0 var(--surface-edge),
      0 10px 30px -10px rgba(0, 0, 0, 0.5);
    color: var(--text);
    opacity: 0;
    transform: translateY(-6px);
    transition:
      width 0.38s var(--ease-out),
      height 0.38s var(--ease-out),
      border-radius 0.38s var(--ease-out),
      box-shadow 0.3s ease,
      opacity 0.4s ease,
      transform 0.5s var(--spring);
  }
  .notch.ready {
    opacity: 1;
    transform: none;
  }
  .notch.open,
  .notch.toast {
    --r: 26px;
    --ear: 14px;
    transition:
      width 0.56s var(--spring),
      height 0.56s var(--spring),
      border-radius 0.5s var(--spring),
      box-shadow 0.3s ease,
      opacity 0.4s ease,
      transform 0.5s var(--spring);
    box-shadow:
      inset 0 -0.5px 0 var(--surface-edge),
      inset 0.5px 0 0 var(--surface-edge),
      inset -0.5px 0 0 var(--surface-edge),
      0 24px 60px -18px rgba(0, 0, 0, 0.65),
      0 4px 14px rgba(0, 0, 0, 0.22);
  }

  /* Lengkung cekung di sudut atas, seperti poni MacBook. */
  .ear {
    position: absolute;
    top: 0;
    width: var(--ear);
    height: var(--ear);
    pointer-events: none;
    transition:
      width 0.4s var(--spring),
      height 0.4s var(--spring);
  }
  .ear.l {
    right: 100%;
    background: radial-gradient(circle at 0 100%, transparent calc(var(--ear) - 0.5px), var(--surface) var(--ear));
  }
  .ear.r {
    left: 100%;
    background: radial-gradient(circle at 100% 100%, transparent calc(var(--ear) - 0.5px), var(--surface) var(--ear));
  }

  .clip {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    overflow: hidden;
  }

  .glow {
    position: absolute;
    inset: 0;
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.6s ease;
    background:
      radial-gradient(120% 90% at 0% 0%, color-mix(in srgb, var(--art-1) 34%, transparent), transparent 60%),
      radial-gradient(110% 100% at 100% 100%, color-mix(in srgb, var(--art-2) 28%, transparent), transparent 62%);
  }
  :global(.notch-root[data-theme="artwork"]) .glow {
    opacity: 1;
  }

  .layer {
    position: absolute;
    top: 0;
    left: 50%;
    opacity: 0;
    pointer-events: none;
    transform: translateX(-50%) scale(0.96);
    filter: blur(3px);
    transition:
      opacity 0.16s ease,
      transform 0.3s var(--ease-out),
      filter 0.2s ease;
  }
  .layer.show {
    opacity: 1;
    pointer-events: auto;
    transform: translateX(-50%);
    filter: none;
    transition:
      opacity 0.28s ease 0.08s,
      transform 0.5s var(--spring) 0.04s,
      filter 0.3s ease 0.06s;
  }
  .layer.mini {
    width: 100%;
    height: 34px;
  }
  .layer.toast-layer {
    width: 380px;
    height: 64px;
  }

  .inner {
    padding: 10px 14px 16px;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 2px 0 12px;
  }
  .actions {
    display: flex;
    gap: 2px;
  }

  .panel {
    position: relative;
  }

  .inline-toast {
    margin-top: 12px;
  }
</style>
