<svelte:options namespace="svg" />

<script lang="ts">
  // Robot kecil yang menggantung dengan satu tangan. Wajahnya layar, antenanya berkedip.
  import Face from "./Face.svelte";
  import type { Rig } from "./rig";

  let { r }: { r: Rig } = $props();
  const uid = $props.id();

  // Tangan bebas melambai saat disentuh atau senang.
  const wave = $derived(r.wing > 0.05 ? -70 * r.wing + Math.sin(r.t * 11) * 22 * r.wing : Math.sin(r.t * 1.6) * 5 - r.spin * 8);
  const kick = $derived(Math.sin(r.t * 10) * r.kick * 14);
  const blinkOn = $derived(Math.sin(r.t * 3.2) > 0.2);
  const eyeColor = $derived(r.mood === "love" ? "#ff6fa5" : r.mood === "focus" ? "#ffcf5c" : r.mood === "think" ? "#a78bfa" : "#5ee7ff");
</script>

<defs>
  <linearGradient id="rb-shell-{uid}" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#f7f9fc" />
    <stop offset="1" stop-color="#c9d3df" />
  </linearGradient>
  <filter id="rb-glow-{uid}" x="-50%" y="-50%" width="200%" height="200%">
    <feGaussianBlur stdDeviation="0.9" result="b" />
    <feMerge><feMergeNode in="b" /><feMergeNode in="SourceGraphic" /></feMerge>
  </filter>
</defs>

<!-- Lengan yang berpegangan -->
<path d="M0 3V13" stroke="#9aa7b6" stroke-width="3.4" stroke-linecap="round" />
<circle cx="0" cy="7.5" r="1.6" fill="#7d8a99" />
<path d="M-3.4 2.6Q0 -1.4 3.4 2.6" fill="none" stroke="#7d8a99" stroke-width="2.6" stroke-linecap="round" />

<!-- Kaki -->
<g stroke="#9aa7b6" stroke-width="3" stroke-linecap="round">
  <path d="M-4.5 53L{-4.5 + Math.sin((kick * Math.PI) / 180) * 7} {61}" />
  <path d="M4.5 53L{4.5 - Math.sin((kick * Math.PI) / 180) * 7} {61}" />
</g>
<rect x={-8.4 + Math.sin((kick * Math.PI) / 180) * 7} y="60" width="7.4" height="3.4" rx="1.7" fill="#ff6b6b" />
<rect x={1 - Math.sin((kick * Math.PI) / 180) * 7} y="60" width="7.4" height="3.4" rx="1.7" fill="#ff6b6b" />

<!-- Badan -->
<rect x="-10.5" y="37.5" width="21" height="17" rx="5.5" fill="url(#rb-shell-{uid})" />
<circle cx="0" cy="45.5" r="2.6" fill={eyeColor} opacity={r.kick > 0.3 ? 0.6 + 0.4 * Math.abs(Math.sin(r.t * 6)) : 0.7} filter="url(#rb-glow-{uid})" />

<!-- Tangan bebas -->
<g transform="rotate({wave} -10 40)">
  <path d="M-10 40L-17 49" stroke="#9aa7b6" stroke-width="3" stroke-linecap="round" />
  <circle cx="-17.6" cy="50" r="2.6" fill="#7d8a99" />
</g>

<!-- Kepala -->
<rect x="-2.5" y="34" width="5" height="4" fill="#9aa7b6" />
<path d="M-10 13.5L-13.4 6.5" stroke="#9aa7b6" stroke-width="1.6" stroke-linecap="round" />
<circle cx="-13.8" cy="5.6" r="2.4" fill={blinkOn || r.mood === "think" ? "#ff6b6b" : "#b04848"} filter={blinkOn ? `url(#rb-glow-${uid})` : undefined} />
<rect x="-15.5" y="12" width="31" height="24" rx="8" fill="url(#rb-shell-{uid})" />
<circle cx="-15.8" cy="24" r="2" fill="#ff6b6b" />
<circle cx="15.8" cy="24" r="2" fill="#ff6b6b" />
<rect x="-11.5" y="15.5" width="23" height="17" rx="5.5" fill="#0e1726" />
<g filter="url(#rb-glow-{uid})">
  <Face x={0} y={23} gap={10} size={3} look={r.look} open={r.open} mood={r.mood} style="glow" color={eyeColor} />
  {#if r.mood === "surprised"}
    <rect x="-1.6" y="27.6" width="3.2" height="2.4" rx="1.2" fill={eyeColor} />
  {:else if r.mood !== "sleepy"}
    <path d="M-2.6 28.2Q0 {r.mood === 'happy' || r.hover ? 30.4 : 29.2} 2.6 28.2" fill="none" stroke={eyeColor} stroke-width="1.1" stroke-linecap="round" />
  {/if}
</g>
<rect x="-11.5" y="15.5" width="23" height="6" rx="3" fill="#fff" opacity="0.06" />
