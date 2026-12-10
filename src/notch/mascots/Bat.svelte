<svelte:options namespace="svg" />

<script lang="ts">
  // Kelelawar ungu yang tidur terbalik di tepi poni. Sayapnya terbuka saat bangun atau disentuh.
  import Face from "./Face.svelte";
  import type { Rig } from "./rig";

  let { r }: { r: Rig } = $props();
  const uid = $props.id();

  const spread = $derived(0.3 + 0.7 * r.wing);
  const flap = $derived.by(() => {
    if (r.wing < 0.05) return 0;
    const fast = r.kick > 0.5 || r.mood === "surprised";
    return Math.sin(r.t * (fast ? 17 : 4.5)) * (fast ? 22 : 7) * r.wing;
  });
  // Kepala terbalik: pandangan ikut dibalik supaya tetap melirik ke arah kursor.
  const look = $derived({ x: -r.look.x, y: -r.look.y });
  const WING = "M-5 9Q-17 1 -31 5Q-27 12 -28.5 18.5Q-22.5 16.5 -19.5 23.5Q-14.5 20.5 -10.5 28.5Q-8 21.5 -5 21Z";
</script>

<defs>
  <linearGradient id="bat-body-{uid}" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#8f78cc" />
    <stop offset="1" stop-color="#57428a" />
  </linearGradient>
</defs>

<!-- Kaki mencengkeram tepi -->
<g stroke="#2a1f40" stroke-width="1.7" stroke-linecap="round" fill="none">
  <path d="M-3.4 9L-3.6 2M-3.6 2Q-5.6 0.4 -4.8 -1.2" />
  <path d="M3.4 9L3.6 2M3.6 2Q5.6 0.4 4.8 -1.2" />
</g>

<!-- Sayap -->
{#each [-1, 1] as side (side)}
  <g transform="scale({side} 1) rotate({-flap} -5 10) translate(-5 0) scale({spread} 1) translate(5 0)">
    <path d={WING} fill="#5d4796" stroke="#a48fe0" stroke-width="0.7" stroke-opacity="0.7" />
    <g stroke="#a993e6" stroke-width="0.8" fill="none" stroke-linecap="round" opacity={0.4 + 0.5 * r.wing}>
      <path d="M-5 10L-28 6.5" /><path d="M-8 12L-21 21" /><path d="M-6.5 14L-11 26" />
    </g>
  </g>
{/each}

<!-- Badan -->
<ellipse cx="0" cy="20" rx="9.6" ry="12.2" fill="url(#bat-body-{uid})" />
<ellipse cx="0" cy="21" rx="5.4" ry="8" fill="#c9b8f0" opacity="0.5" />

<!-- Kepala (terbalik) -->
<g transform="rotate(180 0 34)">
  <path d="M-8 30L-9.6 20.5L-3.2 26.5Z" fill="#7560ad" />
  <path d="M8 30L9.6 20.5L3.2 26.5Z" fill="#7560ad" />
  <path d="M-6.9 27.5L-8 23.5L-4.8 26.6Z" fill="#c4b2e8" opacity="0.7" />
  <path d="M6.9 27.5L8 23.5L4.8 26.6Z" fill="#c4b2e8" opacity="0.7" />
  <circle cx="0" cy="34" r="9.6" fill="#7a64b4" />
  <Face x={0} y={32.6} gap={8.4} size={2.9} {look} open={r.open} mood={r.mood} style="white" />
  <ellipse cx="-6.4" cy="36.2" rx="1.9" ry="1.1" fill="#ff8fb7" opacity="0.5" />
  <ellipse cx="6.4" cy="36.2" rx="1.9" ry="1.1" fill="#ff8fb7" opacity="0.5" />
  {#if r.mood === "surprised"}
    <ellipse cx="0" cy="38.2" rx="1.5" ry="1.8" fill="#1d1430" />
  {:else}
    <path d="M-2.4 37Q0 38.8 2.4 37" fill="none" stroke="#1d1430" stroke-width="1" stroke-linecap="round" />
    <path d="M-1.4 37.5L-1 39.2L-0.5 37.7Z" fill="#fff" />
    <path d="M1.4 37.5L1 39.2L0.5 37.7Z" fill="#fff" />
  {/if}
</g>
