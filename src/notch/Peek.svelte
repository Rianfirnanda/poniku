<script lang="ts">
  // Intip lagu: muncul sebentar saat lagu berganti, lalu poni mengecil lagi.
  import MusicIcon from "@lucide/svelte/icons/music";
  import { store } from "./state.svelte";
  import Bars from "./ui/Bars.svelte";

  const p = $derived(store.peek);
</script>

{#if p}
  <div class="peek">
    <div class="art">
      {#if store.thumb && store.thumbKey === p.key}
        <img src={store.thumb} alt="" />
      {:else}
        <MusicIcon size={18} strokeWidth={2} />
      {/if}
    </div>
    <div class="meta">
      <div class="title">{p.title}</div>
      <div class="artist">{p.artist || p.app}</div>
    </div>
    <Bars active={!!store.media?.playing} count={5} height={18} />
  </div>
{/if}

<style>
  .peek {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 100%;
    padding: 10px 18px 12px 12px;
  }
  .art {
    flex: none;
    width: 46px;
    height: 46px;
    border-radius: 12px;
    overflow: hidden;
    display: grid;
    place-items: center;
    background: var(--fill);
    color: var(--text-2);
    box-shadow: 0 6px 18px -6px color-mix(in srgb, var(--art-1) 70%, transparent);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .meta {
    flex: 1;
    min-width: 0;
  }
  .title {
    font-size: 14px;
    font-weight: 650;
    letter-spacing: -0.015em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .artist {
    margin-top: 1px;
    font-size: 12.5px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
