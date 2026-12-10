<script lang="ts">
  import { store } from "./state.svelte";
  import { visiblePages } from "./pages";

  const pages = $derived(visiblePages(store.settings.hiddenPages));
</script>

<div class="dots" role="tablist" aria-label="Halaman poni">
  {#each pages as p (p.id)}
    <button
      role="tab"
      aria-selected={store.panel === p.id}
      aria-label={p.title || "Musik"}
      title={p.title || "Musik"}
      class:on={store.panel === p.id}
      style:--hue={p.hue}
      onclick={() => (store.panel = p.id)}
    ><i></i></button>
  {/each}
</div>

<style>
  .dots {
    display: flex;
    justify-content: center;
    align-items: center;
    height: 16px;
  }
  button {
    display: grid;
    place-items: center;
    height: 16px;
    padding: 0 2px;
  }
  i {
    display: block;
    width: 4px;
    height: 4px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--hue) 38%, rgba(255, 255, 255, 0.18));
    transition:
      width 0.45s var(--spring),
      background 0.25s ease,
      box-shadow 0.3s ease,
      transform 0.3s var(--spring);
  }
  button:hover i {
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
</style>
