<svelte:options namespace="svg" />

<script lang="ts">
  // Laba-laba merah bergelantungan di benang dari tepi bawah poni.
  import Face from "./Face.svelte";
  import type { Rig } from "./rig";

  let { r }: { r: Rig } = $props();
  const uid = $props.id();

  const cy = $derived(r.L + 15);
  const deg = Math.PI / 180;
  const BASE = [-38, -8, 22, 52];

  // Kaki: pangkal di badan, lutut terangkat ke luar, ujung turun.
  const legs = $derived.by(() => {
    const amp = r.hover ? 11 : r.kick > 0.3 ? 7 : r.mood === "sleepy" ? 0.6 : 2.2;
    const speed = r.hover ? 16 : r.kick > 0.3 ? 9 : 2.2;
    const out: string[] = [];
    for (const side of [-1, 1]) {
      BASE.forEach((b, i) => {
        // Kaki ikut tertinggal sedikit saat badan berayun.
        const a = (b + Math.sin(r.t * speed + i * 1.4 + (side > 0 ? 0 : 2)) * amp - r.spin * 4 * side) * deg;
        const ca = Math.cos(a);
        const sa = Math.sin(a);
        const x0 = side * ca * 10;
        const y0 = cy + sa * 9;
        const kx = side * ca * 18;
        const ky = cy + sa * 16 - 7;
        const fa = a + 30 * deg;
        const fx = side * Math.cos(fa) * 25;
        const fy = cy + Math.sin(fa) * 22 + 2;
        out.push(`M${x0.toFixed(2)} ${y0.toFixed(2)}Q${kx.toFixed(2)} ${ky.toFixed(2)} ${fx.toFixed(2)} ${fy.toFixed(2)}`);
      });
    }
    return out;
  });
</script>

<defs>
  <radialGradient id="sp-body-{uid}" cx="0.36" cy="0.3" r="0.8">
    <stop offset="0" stop-color="#ff6b7d" />
    <stop offset="0.55" stop-color="#e01e3c" />
    <stop offset="1" stop-color="#8e0c24" />
  </radialGradient>
</defs>

<!-- Benang -->
<line x1="0" y1="-6" x2="0" y2={cy - 12} stroke="rgba(235,240,255,0.8)" stroke-width="1" />
<line x1="0" y1="-6" x2="0" y2={cy - 12} stroke="rgba(255,255,255,0.35)" stroke-width="2.6" stroke-linecap="round" opacity="0.25" />

<g stroke="#b3122f" stroke-width="2.2" stroke-linecap="round" fill="none">
  {#each legs as d, i (i)}<path {d} />{/each}
</g>

<circle cx="0" cy={cy} r="13.5" fill="url(#sp-body-{uid})" />
<!-- Kilau dan garis halus di punggung -->
<ellipse cx="-4.5" cy={cy - 6.5} rx="4.6" ry="2.6" fill="#fff" opacity="0.32" transform="rotate(-24 -4.5 {cy - 6.5})" />
<path d="M-7 {cy + 9}Q0 {cy + 12.5} 7 {cy + 9}" fill="none" stroke="#7a0a1f" stroke-width="1" opacity="0.5" />

<Face x={0} y={cy + 1} gap={11} size={4.3} look={r.look} open={r.open} mood={r.mood} style="white" />
<ellipse cx="-8.5" cy={cy + 6} rx="2.6" ry="1.4" fill="#ff9fb0" opacity="0.55" />
<ellipse cx="8.5" cy={cy + 6} rx="2.6" ry="1.4" fill="#ff9fb0" opacity="0.55" />
{#if r.mood === "happy" || r.mood === "love" || r.hover}
  <path d="M-2.6 {cy + 7.2}Q0 {cy + 9.8} 2.6 {cy + 7.2}" fill="none" stroke="#5c0716" stroke-width="1.3" stroke-linecap="round" />
{:else if r.mood === "surprised"}
  <ellipse cx="0" cy={cy + 8.4} rx="1.7" ry="2.1" fill="#5c0716" />
{:else}
  <path d="M-1.8 {cy + 7.8}Q0 {cy + 8.9} 1.8 {cy + 7.8}" fill="none" stroke="#5c0716" stroke-width="1.1" stroke-linecap="round" />
{/if}
