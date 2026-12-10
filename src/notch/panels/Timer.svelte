<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import { fly } from "svelte/transition";
  import Play from "@lucide/svelte/icons/play";
  import Pause from "@lucide/svelte/icons/pause";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import Flag from "@lucide/svelte/icons/flag";
  import Plus from "@lucide/svelte/icons/plus";
  import Minus from "@lucide/svelte/icons/minus";
  import {
    store,
    timerSet,
    timerAdjust,
    timerToggle,
    timerReset,
    stopwatchToggle,
    stopwatchLap,
    stopwatchReset,
  } from "../state.svelte";

  let tab = $state<"timer" | "stopwatch">(store.stopwatch.running ? "stopwatch" : "timer");
  const PRESETS = [1, 3, 5, 10, 15, 25, 30, 60];

  const left = $derived(store.timerLeft);
  const progress = $derived(store.timer.total > 0 ? left / store.timer.total : 0);
  const done = $derived(!store.timer.running && left === 0);

  // Stopwatch diperbarui tiap bingkai supaya sepersepuluh detiknya mengalir.
  let frameNow = $state(Date.now());
  $effect(() => {
    if (!store.stopwatch.running || !store.open) return;
    let raf = 0;
    const loop = () => {
      frameNow = Date.now();
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  });
  const swMs = $derived(store.stopwatch.acc + (store.stopwatch.running ? Math.max(0, frameNow - store.stopwatch.startedAt) : 0));

  function clock(ms: number) {
    const total = Math.ceil(ms / 1000);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    const mm = String(m).padStart(2, "0");
    const ss = String(s).padStart(2, "0");
    return h ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
  }
  function sw(ms: number) {
    const m = Math.floor(ms / 60000);
    const s = Math.floor((ms % 60000) / 1000);
    const t = Math.floor((ms % 1000) / 100);
    return { main: `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`, tenth: `,${t}` };
  }
  const swText = $derived(sw(swMs));

  function adjust(min: number) {
    timerAdjust(min * 60_000);
  }

  const R = 46;
  const C = 2 * Math.PI * R;
</script>

<div class="timer">
  <div class="dial" class:done class:running={tab === "timer" ? store.timer.running : store.stopwatch.running}>
    <svg width="112" height="112" viewBox="0 0 112 112" aria-hidden="true">
      <defs>
        <linearGradient id="tg" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stop-color="#ffb347" />
          <stop offset="1" stop-color="#ff375f" />
        </linearGradient>
      </defs>
      <circle cx="56" cy="56" r={R} class="track" />
      {#if tab === "timer"}
        <circle cx="56" cy="56" r={R} class="prog" stroke-dasharray={C} stroke-dashoffset={C * (1 - progress)} />
      {:else}
        <circle cx="56" cy="56" r={R} class="prog sw" stroke-dasharray="6 {C / 60 - 6}" style:rotate="{((swMs / 1000) % 60) * 6}deg" />
      {/if}
    </svg>
    <div class="readout">
      {#if tab === "timer"}
        <span class="big tnum">{clock(left)}</span>
        <span class="cap">{done ? tr("Selesai") : store.timer.running ? tr("berjalan") : tr("siap")}</span>
      {:else}
        <span class="big tnum">{swText.main}<small>{swText.tenth}</small></span>
        <span class="cap">{store.stopwatch.laps.length ? tr("{n} putaran", { n: store.stopwatch.laps.length }) : "stopwatch"}</span>
      {/if}
    </div>
  </div>

  <div class="side">
    <div class="seg" role="tablist">
      <button role="tab" class:on={tab === "timer"} aria-selected={tab === "timer"} onclick={() => (tab = "timer")}>Timer</button>
      <button role="tab" class:on={tab === "stopwatch"} aria-selected={tab === "stopwatch"} onclick={() => (tab = "stopwatch")}>
        Stopwatch
      </button>
      <span class="thumb" style:translate={tab === "timer" ? "0" : "100%"}></span>
    </div>

    {#if tab === "timer"}
      <div class="presets" in:fly={{ x: -10, duration: 260 }}>
        {#each PRESETS as p (p)}
          <button
            class="chip tnum"
            class:sel={store.timer.total === p * 60_000}
            onclick={() => timerSet(p * 60_000)}>{p}m</button
          >
        {/each}
      </div>
      <div class="ctl">
        <button class="mini" title={tr("Kurangi 1 menit")} onclick={() => adjust(-1)}><Minus size={14} strokeWidth={2.4} /></button>
        <button class="go" onclick={timerToggle}>
          {#if store.timer.running}<Pause size={15} fill="currentColor" strokeWidth={1.5} /> {tr("Jeda")}{:else}<Play
              size={15}
              fill="currentColor"
              strokeWidth={1.5}
            /> {tr("Mulai")}{/if}
        </button>
        <button class="mini" title={tr("Tambah 1 menit")} onclick={() => adjust(1)}><Plus size={14} strokeWidth={2.4} /></button>
        <button class="mini" title={tr("Ulang")} onclick={timerReset}><RotateCcw size={13} strokeWidth={2.4} /></button>
      </div>
    {:else}
      <ol class="laps scroll" in:fly={{ x: 10, duration: 260 }}>
        {#each store.stopwatch.laps as l, i (store.stopwatch.laps.length - i)}
          {@const prev = store.stopwatch.laps[i + 1] ?? 0}
          <li in:fly={{ y: -6, duration: 220 }}>
            <span class="ln">{tr("Putaran")} {store.stopwatch.laps.length - i}</span>
            <span class="tnum">+{sw(l - prev).main}{sw(l - prev).tenth}</span>
          </li>
        {:else}
          <li class="empty">{tr("Tekan Putaran untuk mencatat waktu.")}</li>
        {/each}
      </ol>
      <div class="ctl">
        <button class="go" onclick={stopwatchToggle}>
          {#if store.stopwatch.running}<Pause size={15} fill="currentColor" strokeWidth={1.5} /> {tr("Jeda")}{:else}<Play
              size={15}
              fill="currentColor"
              strokeWidth={1.5}
            /> {tr("Mulai")}{/if}
        </button>
        <button class="mini wide" disabled={!store.stopwatch.running} onclick={stopwatchLap}><Flag size={13} strokeWidth={2.4} /> {tr("Putaran")}</button>
        <button class="mini" title={tr("Ulang")} onclick={stopwatchReset}><RotateCcw size={13} strokeWidth={2.4} /></button>
      </div>
    {/if}
  </div>
</div>

<style>
  .timer {
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 2px 16px 4px;
  }
  .dial {
    position: relative;
    flex: none;
    width: 112px;
    height: 112px;
  }
  .dial svg {
    transform: rotate(-90deg);
    overflow: visible;
  }
  .track {
    fill: none;
    stroke: rgb(var(--ink) / 0.08);
    stroke-width: 9;
  }
  .prog {
    fill: none;
    stroke: url(#tg);
    stroke-width: 9;
    stroke-linecap: round;
    transition: stroke-dashoffset 0.3s linear;
    filter: drop-shadow(0 0 6px rgba(255, 94, 87, 0.55));
  }
  .prog.sw {
    transform-origin: 56px 56px;
    stroke-linecap: butt;
    transition: none;
    filter: none;
    stroke-width: 7;
  }
  .dial.done .prog,
  .dial.done .track {
    animation: pulse 1s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      stroke: rgba(255, 94, 87, 0.6);
    }
  }
  .readout {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
  .big {
    font-size: 23px;
    font-weight: 700;
    letter-spacing: -0.03em;
    color: rgb(var(--ink));
  }
  .big small {
    font-size: 14px;
    color: rgb(var(--ink) / 0.55);
  }
  .cap {
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: rgb(var(--ink) / 0.42);
  }
  .running .cap {
    color: #ff8f80;
  }

  .side {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .seg {
    position: relative;
    display: grid;
    grid-template-columns: 1fr 1fr;
    padding: 2px;
    border-radius: 9px;
    background: rgb(var(--ink) / 0.07);
  }
  .seg button {
    position: relative;
    z-index: 1;
    height: 24px;
    font-size: 12px;
    font-weight: 600;
    color: rgb(var(--ink) / 0.55);
    transition: color 0.2s;
  }
  .seg button.on {
    color: rgb(var(--ink));
  }
  .thumb {
    position: absolute;
    top: 2px;
    left: 2px;
    width: calc(50% - 2px);
    height: 24px;
    border-radius: 7px;
    background: rgb(var(--ink) / 0.14);
    transition: translate 0.45s var(--spring);
  }
  .presets {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 5px;
  }
  .chip {
    height: 24px;
    border-radius: 8px;
    font-size: 12px;
    font-weight: 650;
    color: rgb(var(--ink) / 0.8);
    background: rgb(var(--ink) / 0.06);
    transition:
      background 0.2s,
      color 0.2s,
      transform 0.3s var(--spring);
  }
  .chip:hover:not(:disabled) {
    background: rgba(255, 94, 87, 0.22);
    transform: translateY(-1px);
  }
  .chip.sel {
    background: linear-gradient(135deg, #ff8a4c, #ff375f);
    color: rgb(var(--ink));
  }
  .chip:disabled {
    opacity: 0.4;
  }
  .ctl {
    display: flex;
    gap: 6px;
  }
  .go {
    flex: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 32px;
    border-radius: 16px;
    font-size: 13px;
    font-weight: 700;
    color: #fff;
    background: linear-gradient(135deg, #ff8a4c, #ff375f);
    box-shadow: 0 6px 16px -6px rgba(255, 55, 95, 0.7);
    transition: transform 0.3s var(--spring), filter 0.2s;
  }
  .go:hover {
    filter: brightness(1.1);
  }
  .go:active {
    transform: scale(0.95);
  }
  .mini {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    width: 32px;
    height: 32px;
    border-radius: 16px;
    color: rgb(var(--ink));
    background: rgb(var(--ink) / 0.09);
    font-size: 12px;
    font-weight: 600;
    transition: background 0.15s, transform 0.3s var(--spring);
  }
  .mini.wide {
    width: auto;
    padding: 0 12px;
  }
  .mini:hover:not(:disabled) {
    background: rgb(var(--ink) / 0.16);
  }
  .mini:active:not(:disabled) {
    transform: scale(0.9);
  }
  .mini:disabled {
    opacity: 0.35;
  }
  .laps {
    list-style: none;
    height: 54px;
    overflow-y: auto;
    scroll-snap-type: y mandatory;
  }
  .laps li {
    display: flex;
    justify-content: space-between;
    height: 18px;
    line-height: 18px;
    padding: 0 2px;
    scroll-snap-align: start;
    font-size: 12px;
    color: rgb(var(--ink) / 0.85);
  }
  .laps .ln {
    color: rgb(var(--ink) / 0.5);
  }
  .laps .empty {
    color: rgb(var(--ink) / 0.4);
  }
</style>
