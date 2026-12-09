<script lang="ts">
  import { fade } from "svelte/transition";
  import MusicIcon from "@lucide/svelte/icons/music";
  import { store } from "./state.svelte";
  import { activeLine } from "../lib/lyrics";
  import { mmss } from "../lib/format";

  let { width = $bindable(220) }: { width?: number } = $props();

  const m = $derived(store.media);
  const playing = $derived(!!m?.present && m.playing);
  const pomoOn = $derived(store.pomo.running);

  const line = $derived.by(() => {
    if (!playing || !store.settings.lyricsInNotch || store.lyricsStatus !== "ok" || !store.lyrics) return "";
    const ls = store.lyrics.synced;
    if (!ls.length || store.lyricsKey !== m?.key) return "";
    const i = activeLine(ls, store.positionMs + 250);
    return i >= 0 ? ls[i].text : "";
  });

  const now = $derived(new Date(store.now));
  const clock = $derived(
    new Intl.DateTimeFormat("id-ID", { hour: "2-digit", minute: "2-digit", hour12: false }).format(now),
  );
  const day = $derived(new Intl.DateTimeFormat("id-ID", { weekday: "short", day: "numeric" }).format(now).replace(",", ""));

  let measure: HTMLSpanElement | undefined = $state();
  let textW = $state(0);

  $effect(() => {
    void line;
    if (measure) textW = measure.offsetWidth;
  });

  $effect(() => {
    const side = 28 + (pomoOn ? 70 : 26);
    width = line ? Math.min(560, Math.max(260, side * 2 + Math.min(textW, 400) + 20)) : pomoOn ? 250 : 220;
  });

  const pomoProgress = $derived.by(() => {
    const total = (store.pomo.mode === "focus" ? store.settings.focusMin : store.settings.breakMin) * 60_000;
    return total > 0 ? 1 - store.pomoLeft / total : 0;
  });
</script>

<div class="mini">
  <div class="side left">
    {#if playing}
      <div class="art" in:fade={{ duration: 200 }}>
        {#if store.thumb}
          <img src={store.thumb} alt="" />
        {:else}
          <MusicIcon size={11} strokeWidth={2.4} />
        {/if}
      </div>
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
    {:else if playing}
      <span class="eq" aria-hidden="true" in:fade={{ duration: 200 }}><i></i><i></i><i></i><i></i></span>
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
    height: 34px;
    padding: 0 16px 1px;
    gap: 10px;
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
    width: 20px;
    height: 20px;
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
  .eq {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 14px;
  }
  .eq i {
    display: block;
    width: 2.5px;
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
    transform-origin: center;
    animation: eq 1s ease-in-out infinite;
  }
  .eq i:nth-child(2) {
    animation-delay: -0.35s;
  }
  .eq i:nth-child(3) {
    animation-delay: -0.7s;
  }
  .eq i:nth-child(4) {
    animation-delay: -0.15s;
  }
  @keyframes eq {
    0%,
    100% {
      transform: scaleY(0.3);
    }
    50% {
      transform: scaleY(1);
    }
  }
</style>
