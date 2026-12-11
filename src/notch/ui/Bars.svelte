<script lang="ts">
  // Equalizer kecil seperti visualizer audio. Geraknya murni CSS (transform), jadi tidak ada
  // kerja JavaScript per bingkai dan prosesor utama tetap lengang.
  let { active = true, count = 4, height = 14 }: { active?: boolean; count?: number; height?: number } = $props();

  // Tiap batang punya kecepatan dan awal berbeda supaya geraknya tampak acak.
  const bars = $derived(
    Array.from({ length: count }, (_, i) => ({
      dur: (0.58 + ((i * 37) % 5) * 0.12).toFixed(2),
      delay: (-(((i * 53) % 7) * 0.17)).toFixed(2),
      edge: i === 0 || i === count - 1,
    })),
  );
</script>

<span class="bars" class:paused={!active} style:height="{height}px" aria-hidden="true">
  {#each bars as b, i (i)}
    <i class:edge={b.edge} style:animation-duration="{b.dur}s" style:animation-delay="{b.delay}s"></i>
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
    transform: scaleY(0.3);
    animation: eq 0.8s ease-in-out infinite alternate;
    transition:
      transform 0.4s var(--ease-out),
      opacity 0.4s ease;
  }
  @keyframes eq {
    0% {
      transform: scaleY(0.24);
    }
    38% {
      transform: scaleY(0.95);
    }
    64% {
      transform: scaleY(0.46);
    }
    100% {
      transform: scaleY(0.82);
    }
  }
  /* Batang di ujung sedikit lebih rendah. */
  i.edge {
    animation-name: eq-edge;
  }
  @keyframes eq-edge {
    0% {
      transform: scaleY(0.22);
    }
    38% {
      transform: scaleY(0.7);
    }
    64% {
      transform: scaleY(0.36);
    }
    100% {
      transform: scaleY(0.6);
    }
  }
  .paused i {
    animation: none;
    transform: scaleY(0.22);
    opacity: 0.55;
  }
</style>
