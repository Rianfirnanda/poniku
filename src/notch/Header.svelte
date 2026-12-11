<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { fly } from "svelte/transition";
  import { backOut } from "svelte/easing";
  import Pin from "@lucide/svelte/icons/pin";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import Zap from "@lucide/svelte/icons/zap";
  import Smile from "@lucide/svelte/icons/smile";
  import { openSettings } from "../lib/api";
  import { store, cycleMascot, showToast } from "./state.svelte";
  import { dtf } from "../lib/format";
  import Bars from "./ui/Bars.svelte";
  import Eyes from "./Eyes.svelte";
  import type { Component } from "svelte";

  // `live`: poni sedang terbuka. Selain itu kepala ini tersembunyi, jadi matanya diam.
  let {
    title = "",
    hue = "#fff",
    icon,
    compact = false,
    live = true,
  }: { title?: string; hue?: string; icon?: Component; compact?: boolean; live?: boolean } = $props();

  // Tanggal dan jam berubah paling cepat tiap menit, jadi dihitung ulang tiap menit saja.
  const minute = $derived(Math.floor(store.now / 60_000) * 60_000);
  const date = $derived(
    // Halaman sempit tidak menampilkan tahun, supaya judul di kiri tidak terpotong.
    dtf({ weekday: "short", day: "numeric", month: "short", year: compact ? undefined : "numeric" })
      .format(minute)
      .replace(",", ""),
  );
  const time = $derived(dtf({ hour: "2-digit", minute: "2-digit", hour12: false }).format(minute));

  const bat = $derived(store.battery?.percent ?? null);
  const C = 2 * Math.PI * 6.5;
  const ringColor = $derived(
    store.battery?.charging ? "var(--green)" : bat !== null && bat <= 20 ? "var(--red)" : "var(--green)",
  );
  const ink = $derived(hue === "#ffd60a" ? "#2b2300" : "#fff");
  const playing = $derived(!!store.media?.present && store.media.playing);
</script>

<div class="hdr">
  <div class="left" style:--hue={hue}>
    <Eyes size={10} paused={!live} />
    {#if title}
      {#key title}
        <span class="title" in:fly={{ y: 6, duration: 360, easing: backOut }}>
          {#if icon}
            {@const Icon = icon}
            <span class="chip" style:color={ink}><Icon size={11} strokeWidth={2.4} /></span>
          {/if}
          <span class="tt">{title}</span>
        </span>
      {/key}
    {:else if playing}
      <Bars active={live} count={5} height={13} />
    {/if}
  </div>

  <div class="center">
    {#if bat !== null}
      <span class="ring" title={tr(store.battery?.charging ? "Baterai {n}%, mengisi" : "Baterai {n}%", { n: bat })}>
        <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="8" cy="8" r="6.5" fill="none" stroke={ringColor} stroke-opacity="0.28" stroke-width="2.4" />
          <circle
            cx="8"
            cy="8"
            r="6.5"
            fill="none"
            stroke={ringColor}
            stroke-width="2.4"
            stroke-linecap="round"
            stroke-dasharray={C}
            stroke-dashoffset={C * (1 - bat / 100)}
            transform="rotate(-90 8 8)"
          />
        </svg>
        {#if store.battery?.charging}<span class="bolt"><Zap size={7} strokeWidth={3} fill="currentColor" /></span>{/if}
      </span>
    {/if}
    <button class="when" title={tr("Buka Kalender")} onclick={() => (store.panel = "calendar")}>
      <span class="date">{date}</span>
      <b class="time tnum">{time}</b>
    </button>
  </div>

  <div class="right">
    <button
      class="hbtn"
      title={tr("Ganti tokoh poni")}
      onclick={() => {
        const m = cycleMascot();
        showToast({ icon: "check", title: tr("Tema poni: {name}", { name: tr(m.label) }), body: tr(m.sub), tone: "accent" }, 1800);
      }}
    >
      <Smile size={13} strokeWidth={2.2} />
    </button>
    <button
      class="hbtn"
      class:on={store.pinned}
      title={store.pinned ? tr("Lepas sematan") : tr("Sematkan agar tetap terbuka")}
      aria-pressed={store.pinned}
      onclick={() => (store.pinned = !store.pinned)}
    >
      <Pin size={13} strokeWidth={2.2} />
    </button>
    <button class="hbtn" title={tr("Pengaturan")} onclick={() => openSettings()}>
      <Settings2 size={13} strokeWidth={2.2} />
    </button>
  </div>
</div>

<style>
  .hdr {
    display: grid;
    grid-template-columns: minmax(max-content, 1fr) auto minmax(max-content, 1fr);
    column-gap: 10px;
    align-items: center;
    height: 34px;
    padding: 0 16px;
  }
  .left {
    display: flex;
    align-items: center;
    min-width: 0;
  }
  .left {
    gap: 6px;
  }
  .chip {
    flex: none;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 6px;
    background: var(--hue);
    color: #fff;
    box-shadow: 0 2px 8px -2px color-mix(in srgb, var(--hue) 80%, transparent);
  }
  .title {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 14.5px;
    font-weight: 650;
    letter-spacing: -0.015em;
    color: rgb(var(--ink));
    white-space: nowrap;
    min-width: 0;
  }
  .tt {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .center {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
    white-space: nowrap;
  }
  .ring {
    position: relative;
    display: grid;
    place-items: center;
  }
  .bolt {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--green);
  }
  .when {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 24px;
    padding: 0 8px;
    margin: 0 -8px;
    border-radius: 8px;
    font: inherit;
    transition: background 0.15s;
  }
  .when:hover {
    background: rgb(var(--ink) / 0.08);
  }
  .date {
    color: rgb(var(--ink) / 0.86);
    font-weight: 500;
  }
  .time {
    color: rgb(var(--ink));
    font-weight: 700;
  }
  .right {
    display: flex;
    justify-content: flex-end;
    gap: 2px;
    /* Tombol punya ruang di sekeliling ikon; geser agar ikon terakhir sejajar dengan isi halaman. */
    margin-right: -5.5px;
  }
  .hbtn {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 7px;
    color: rgb(var(--ink) / 0.38);
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.25s var(--spring);
  }
  .hbtn:hover {
    color: rgb(var(--ink));
    background: rgb(var(--ink) / 0.09);
  }
  .hbtn:active {
    transform: scale(0.88);
  }
  .hbtn.on {
    color: var(--accent);
  }
</style>
