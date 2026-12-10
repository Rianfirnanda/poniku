<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { onMount } from "svelte";
  import MusicIcon from "@lucide/svelte/icons/music";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import ListChecks from "@lucide/svelte/icons/list-checks";
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import MoonStar from "@lucide/svelte/icons/moon-star";
  import Wrench from "@lucide/svelte/icons/wrench";
  import { store, type Panel } from "./state.svelte";

  const tabs: { id: Panel; label: string; icon: typeof MusicIcon }[] = [
    { id: "music", label: "Musik", icon: MusicIcon },
    { id: "ask", label: "Tanya", icon: Sparkles },
    { id: "today", label: "Hari ini", icon: ListChecks },
    { id: "calendar", label: "Kalender", icon: CalendarDays },
    { id: "prayer", label: "Sholat", icon: MoonStar },
    { id: "tools", label: "Alat", icon: Wrench },
  ];

  let btns: HTMLButtonElement[] = $state([]);
  let ind = $state({ x: 0, w: 0 });
  let fontsReady = $state(0);

  $effect(() => {
    void fontsReady;
    const i = tabs.findIndex((t) => t.id === store.panel);
    const b = btns[i];
    if (b) ind = { x: b.offsetLeft, w: b.offsetWidth };
  });

  onMount(() => {
    document.fonts.ready.then(() => fontsReady++);
  });

  function onKey(e: KeyboardEvent) {
    if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
    const i = tabs.findIndex((t) => t.id === store.panel);
    const n = (i + (e.key === "ArrowRight" ? 1 : -1) + tabs.length) % tabs.length;
    store.panel = tabs[n].id;
    btns[n]?.focus();
  }
</script>

<div class="seg" role="tablist" tabindex="-1" onkeydown={onKey}>
  <span class="ind" style:transform="translateX({ind.x}px)" style:width="{ind.w}px"></span>
  {#each tabs as t, i (t.id)}
    <button
      bind:this={btns[i]}
      role="tab"
      aria-selected={store.panel === t.id}
      class:on={store.panel === t.id}
      onclick={() => (store.panel = t.id)}
    >
      <t.icon size={13} strokeWidth={2.1} />
      <span>{tr(t.label)}</span>
    </button>
  {/each}
</div>

<style>
  .seg {
    position: relative;
    display: flex;
    padding: 2px;
    border-radius: 9px;
    background: var(--fill-2);
    outline: none;
  }
  .ind {
    position: absolute;
    top: 2px;
    bottom: 2px;
    left: 0;
    border-radius: 7px;
    background: rgb(var(--ink) / 0.13);
    box-shadow:
      0 1px 2px rgba(0, 0, 0, 0.3),
      inset 0 0.5px 0 rgb(var(--ink) / 0.12);
    transition:
      transform 0.42s var(--spring),
      width 0.42s var(--spring);
  }
  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding: 0 10px;
    border-radius: 7px;
    color: var(--text-2);
    font-size: 12px;
    font-weight: 550;
    letter-spacing: -0.005em;
    transition: color 0.2s;
    outline: none;
  }
  button:hover {
    color: var(--text);
  }
  button.on {
    color: var(--text);
  }
  button.on :global(svg) {
    color: var(--accent);
  }
  button:focus-visible {
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--accent) 60%, transparent);
  }
</style>
