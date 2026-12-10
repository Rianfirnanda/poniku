<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import { store } from "./state.svelte";
  import { visiblePages } from "./pages";

  let { ongo }: { ongo?: (d: 1 | -1) => void } = $props();

  const pages = $derived(visiblePages(store.settings.hiddenPages));
</script>

<div class="dots">
  <button class="arrow" title={tr("Halaman sebelumnya")} aria-label={tr("Halaman sebelumnya")} onclick={() => ongo?.(-1)}>
    <ChevronLeft size={12} strokeWidth={2.6} />
  </button>
  <div class="list" role="tablist" aria-label={tr("Halaman poni")}>
    {#each pages as p, i (p.id)}
      <button
        role="tab"
        class="dot"
        aria-selected={store.panel === p.id}
        aria-label={p.title || "Musik"}
        title="{tr(p.title || 'Musik')}{i < 9 ? ` (${i + 1})` : ''}"
        class:on={store.panel === p.id}
        style:--hue={p.hue}
        onclick={() => (store.panel = p.id)}
      ><i></i></button>
    {/each}
  </div>
  <button class="arrow" title={tr("Halaman berikutnya")} aria-label={tr("Halaman berikutnya")} onclick={() => ongo?.(1)}>
    <ChevronRight size={12} strokeWidth={2.6} />
  </button>
</div>

<style>
  .dots {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 4px;
    height: 18px;
  }
  .list {
    display: flex;
    align-items: center;
  }
  .dot {
    display: grid;
    place-items: center;
    height: 18px;
    padding: 0 2px;
  }
  i {
    display: block;
    width: 4px;
    height: 4px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--hue) 38%, rgb(var(--ink) / 0.18));
    transition:
      width 0.45s var(--spring),
      background 0.25s ease,
      box-shadow 0.3s ease,
      transform 0.3s var(--spring);
  }
  .dot:hover i {
    background: var(--hue);
    transform: scale(1.4);
  }
  .on i,
  .on:hover i {
    width: 16px;
    transform: none;
    background: var(--hue);
    box-shadow: 0 0 8px color-mix(in srgb, var(--hue) 70%, transparent);
  }
  .arrow {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 6px;
    color: rgb(var(--ink) / 0.3);
    transition:
      color 0.15s,
      background 0.15s,
      transform 0.25s var(--spring);
  }
  .arrow:hover {
    color: rgb(var(--ink));
    background: rgb(var(--ink) / 0.09);
  }
  .arrow:active {
    transform: scale(0.85);
  }
</style>
