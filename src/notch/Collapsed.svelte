<script lang="ts">
  import { locale } from "../lib/i18n.svelte";
  import { fade, scale } from "svelte/transition";
  import { backOut } from "svelte/easing";
  import Bars from "./ui/Bars.svelte";
  import Eyes from "./Eyes.svelte";
  import MusicIcon from "@lucide/svelte/icons/music";
  import { store } from "./state.svelte";
  import { activeLine } from "../lib/lyrics";
  import { mmss } from "../lib/format";

  let { width = $bindable(170), touched = false }: { width?: number; touched?: boolean } = $props();

  const m = $derived(store.media);
  const playing = $derived(!!m?.present && m.playing);
  const pomoOn = $derived(store.pomo.running);
  const timerOn = $derived(!pomoOn && store.timer.running);

  const line = $derived.by(() => {
    if (!playing || !store.settings.lyricsInNotch || store.lyricsStatus !== "ok" || !store.lyrics) return "";
    const ls = store.lyrics.synced;
    if (!ls.length || store.lyricsKey !== m?.key) return "";
    const i = activeLine(ls, store.positionMs + 250);
    return i >= 0 ? ls[i].text : "";
  });

  const now = $derived(new Date(store.now));
  const clock = $derived(
    new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit", hour12: false }).format(now),
  );
  const day = $derived(new Intl.DateTimeFormat(locale(), { weekday: "short", day: "numeric" }).format(now).replace(",", ""));

  let measure: HTMLSpanElement | undefined = $state();
  let textW = $state(0);

  $effect(() => {
    void line;
    if (measure) textW = measure.offsetWidth;
  });

  $effect(() => {
    const side = 24 + (pomoOn || timerOn ? 66 : 24);
    width = line
      ? Math.min(540, Math.max(250, side * 2 + Math.min(textW, 380) + 24))
      : pomoOn || timerOn
        ? 230
        : playing
          ? 196
          : 184;
  });

  const pomoProgress = $derived.by(() => {
    const total = (store.pomo.mode === "focus" ? store.settings.focusMin : store.settings.breakMin) * 60_000;
    return total > 0 ? 1 - store.pomoLeft / total : 0;
  });
</script>

<div class="mini" class:touched>
  <div class="side left">
    {#if playing}
      <div class="art" in:scale={{ start: 0.4, duration: 420, easing: backOut }}>
        {#if store.thumb}
          <img src={store.thumb} alt="" />
        {:else}
          <MusicIcon size={11} strokeWidth={2.4} />
        {/if}
      </div>
    {:else if store.settings.mascot === "eyes"}
      <span class="eyes-wrap" in:scale={{ start: 0.5, duration: 420, easing: backOut }}><Eyes size={13} poke={false} /></span>
    {:else}
      <span class="day" in:fade={{ duration: 200 }}>{day}</span>
    {/if}
  </div>

  <div class="center">
    {#key line}
      {#if line}
        <span class="lyric" in:fade={{ duration: 260, delay: 60 }} out:fade={{ duration: 120 }}>{line}</span>
      {/if}
    {/key}
  </div>

  <div class="side right">
    {#if pomoOn}
      <span class="pomo tnum" in:fade={{ duration: 200 }}>
        <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
          <circle cx="7" cy="7" r="5.5" fill="none" stroke="currentColor" stroke-opacity="0.25" stroke-width="2" />
          <circle
            cx="7"
            cy="7"
            r="5.5"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-dasharray={34.56}
            stroke-dashoffset={34.56 * (1 - pomoProgress)}
            transform="rotate(-90 7 7)"
          />
        </svg>
        {mmss(store.pomoLeft)}
      </span>
    {:else if timerOn}
      <span class="pomo timer tnum" in:fade={{ duration: 200 }}>{mmss(store.timerLeft)}</span>
    {:else if playing}
      <span class="eq" in:scale={{ start: 0.4, duration: 420, easing: backOut }}><Bars active={playing} count={4} height={14} /></span>
    {:else}
      <span class="clock tnum" in:fade={{ duration: 200 }}>{clock}</span>
    {/if}
  </div>
</div>

<span class="measure" bind:this={measure}>{line}</span>

<style>
  .mini {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 30px;
    padding: 0 15px 1px;
    gap: 10px;
    transition: transform 0.5s var(--spring);
  }
  .mini.touched {
    transform: translateY(2px);
  }
  .side {
    flex: none;
    display: flex;
    align-items: center;
    min-width: 26px;
  }
  .side.right {
    justify-content: flex-end;
  }
  .center {
    flex: 1;
    min-width: 0;
    display: grid;
    place-items: center;
  }
  .center > :global(*) {
    grid-area: 1 / 1;
  }
  .lyric,
  .measure {
    font-size: 12.5px;
    font-weight: 560;
    letter-spacing: -0.01em;
    white-space: nowrap;
  }
  .lyric {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--text);
  }
  .measure {
    position: absolute;
    visibility: hidden;
    pointer-events: none;
    left: -9999px;
  }
  .art {
    width: 18px;
    height: 18px;
    border-radius: 5px;
    overflow: hidden;
    display: grid;
    place-items: center;
    background: var(--fill);
    color: var(--text-2);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .day {
    font-size: 12px;
    font-weight: 550;
    color: var(--text-2);
    white-space: nowrap;
  }
  .clock {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
  }
  .pomo {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--accent);
  }
  .timer {
    color: #ff7a70;
  }
  .eyes-wrap {
    display: flex;
    align-items: center;
    margin-left: -5px;
  }
  .eq {
    display: flex;
    align-items: center;
  }
</style>
