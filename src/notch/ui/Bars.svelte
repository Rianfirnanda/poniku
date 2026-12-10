<script lang="ts">
  import { untrack } from "svelte";
  // Equalizer kecil yang bergerak acak seperti visualizer audio sungguhan.
  let { active = true, count = 4, height = 14 }: { active?: boolean; count?: number; height?: number } = $props();

  let levels = $state<number[]>([]);

  $effect(() => {
    const n = count;
    levels = Array.from({ length: n }, () => 0.3);
    if (!active) return;
    const tick = () => {
      levels = levels.map((v, i) => {
        // Bar tengah sedikit lebih tinggi, perubahan dibatasi supaya tetap halus.
        const bias = i === 0 || i === n - 1 ? 0.75 : 1;
        const next = (0.22 + Math.random() * 0.78) * bias;
        return v + (next - v) * 0.85;
      });
    };
    untrack(tick);
    const id = setInterval(tick, 150);
    return () => clearInterval(id);
  });
</script>

<span class="bars" class:paused={!active} style:height="{height}px" aria-hidden="true">
  {#each levels as l, i (i)}
    <i style:transform="scaleY({active ? l : 0.22})"></i>
  {/each}
</span>

<style>
  .bars {
    display: inline-flex;
    align-items: center;
    gap: 2.5px;
  }
  i {
    display: block;
    width: 3px;
    height: 100%;
    border-radius: 3px;
    background: linear-gradient(180deg, var(--art-1), var(--art-2));
    transform-origin: center;
    transition: transform 0.16s cubic-bezier(0.3, 0.7, 0.4, 1);
  }
  .paused i {
    transition-duration: 0.4s;
    opacity: 0.55;
  }
</style>
