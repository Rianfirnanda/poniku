<script lang="ts">
  import { store } from "./state.svelte";
  import { PAGES } from "./pages";
</script>

<div class="dots" role="tablist" aria-label="Halaman poni">
  {#each PAGES as p (p.id)}
    <button
      role="tab"
      aria-selected={store.panel === p.id}
      aria-label={p.title || "Musik"}
      title={p.title || "Musik"}
      class:on={store.panel === p.id}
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
    background: rgba(255, 255, 255, 0.3);
    transition:
      width 0.45s var(--spring),
      background 0.25s ease;
  }
  button:hover i {
    background: rgba(255, 255, 255, 0.6);
  }
  .on i {
    width: 16px;
    background: rgba(255, 255, 255, 0.92);
  }
</style>
