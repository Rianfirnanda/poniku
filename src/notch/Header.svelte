<script lang="ts">
  import { fly } from "svelte/transition";
  import { backOut } from "svelte/easing";
  import Pin from "@lucide/svelte/icons/pin";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import Zap from "@lucide/svelte/icons/zap";
  import Smile from "@lucide/svelte/icons/smile";
  import { openSettings } from "../lib/api";
  import { store, cycleMascot, showToast } from "./state.svelte";
  import Bars from "./ui/Bars.svelte";
  import Eyes from "./Eyes.svelte";
  import type { Component } from "svelte";

  let { title = "", hue = "#fff", icon }: { title?: string; hue?: string; icon?: Component } = $props();

  const now = $derived(new Date(store.now));
  const date = $derived(
    new Intl.DateTimeFormat("id-ID", { weekday: "short", day: "numeric", month: "short", year: "numeric" })
      .format(now)
      .replace(",", ""),
  );
  const time = $derived(new Intl.DateTimeFormat("id-ID", { hour: "2-digit", minute: "2-digit", hour12: false }).format(now));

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
    <Eyes size={10} />
    {#if title}
      {#key title}
        <span class="title" in:fly={{ y: 6, duration: 360, easing: backOut }}>
          {#if icon}
            {@const Icon = icon}
            <span class="chip" style:color={ink}><Icon size={11} strokeWidth={2.4} /></span>
          {/if}
          {title}
        </span>
      {/key}
    {:else if playing}
      <Bars active count={5} height={13} />
    {/if}
  </div>

  <div class="center">
    {#if bat !== null}
      <span class="ring" title="Baterai {bat}%{store.battery?.charging ? ', mengisi' : ''}">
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
    <button class="when" title="Buka Kalender" onclick={() => (store.panel = "calendar")}>
      <span class="date">{date}</span>
      <b class="time tnum">{time}</b>
    </button>
  </div>

  <div class="right">
    <button
      class="hbtn"
      title="Ganti tokoh poni"
      onclick={() => {
        const m = cycleMascot();
        showToast({ icon: "check", title: `Tema poni: ${m.label}`, body: m.sub, tone: "accent" }, 1800);
      }}
    >
      <Smile size={13} strokeWidth={2.2} />
    </button>
    <button
      class="hbtn"
      class:on={store.pinned}
      title={store.pinned ? "Lepas sematan" : "Sematkan agar tetap terbuka"}
      aria-pressed={store.pinned}
      onclick={() => (store.pinned = !store.pinned)}
    >
      <Pin size={13} strokeWidth={2.2} />
    </button>
    <button class="hbtn" title="Pengaturan" onclick={() => openSettings()}>
      <Settings2 size={13} strokeWidth={2.2} />
    </button>
  </div>
</div>

<style>
  .hdr {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    height: 34px;
    padding: 0 12px 0 13px;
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
    color: #fff;
    white-space: nowrap;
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
    background: rgba(255, 255, 255, 0.08);
  }
  .date {
    color: rgba(255, 255, 255, 0.86);
    font-weight: 500;
  }
  .time {
    color: #fff;
    font-weight: 700;
  }
  .right {
    display: flex;
    justify-content: flex-end;
    gap: 2px;
  }
  .hbtn {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 7px;
    color: rgba(255, 255, 255, 0.38);
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.25s var(--spring);
  }
  .hbtn:hover {
    color: #fff;
    background: rgba(255, 255, 255, 0.09);
  }
  .hbtn:active {
    transform: scale(0.88);
  }
  .hbtn.on {
    color: var(--accent);
  }
</style>
