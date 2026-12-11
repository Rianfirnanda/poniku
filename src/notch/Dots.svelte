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
  <div class="pager">
    <button class="arrow" title={tr("Halaman sebelumnya")} aria-label={tr("Halaman sebelumnya")} onclick={() => ongo?.(-1)}>
      <ChevronLeft size={17} strokeWidth={2.6} />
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
      <ChevronRight size={17} strokeWidth={2.6} />
    </button>
  </div>
</div>

<style>
  .dots {
    display: flex;
    justify-content: center;
  }
  .pager {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 3px;
    border-radius: 15px;
    background: rgb(var(--ink) / 0.06);
  }
  .list {
    display: flex;
    align-items: center;
  }
  .dot {
    display: grid;
    place-items: center;
    height: 30px;
    padding: 0 3px;
  }
  i {
    display: block;
    width: 6px;
    height: 6px;
    border-radius: 3px;
    background: color-mix(in srgb, var(--hue) 40%, rgb(var(--ink) / 0.22));
    transition:
      width 0.45s var(--spring),
      background 0.25s ease,
      box-shadow 0.3s ease,
      transform 0.3s var(--spring);
  }
  .dot:hover i {
    background: var(--hue);
    transform: scale(1.35);
  }
  .on i,
  .on:hover i {
    width: 18px;
    transform: none;
    background: var(--hue);
    box-shadow: 0 0 8px color-mix(in srgb, var(--hue) 70%, transparent);
  }
  .arrow {
    display: grid;
    place-items: center;
    width: 40px;
    height: 24px;
    border-radius: 12px;
    color: rgb(var(--ink) / 0.85);
    background: rgb(var(--ink) / 0.1);
    transition:
      color 0.15s,
      background 0.15s,
      transform 0.25s var(--spring);
  }
  .arrow:hover {
    color: rgb(var(--ink));
    background: rgb(var(--ink) / 0.22);
  }
  .arrow:active {
    transform: scale(0.9);
  }
</style>
