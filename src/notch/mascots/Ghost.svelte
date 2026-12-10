<svelte:options namespace="svg" />

<script lang="ts">
  // Hantu kecil yang mengintip dari balik poni. Malu bila didekati, muncul mengagetkan bila diklik.
  import Face from "./Face.svelte";
  import type { Rig } from "./rig";

  let { r }: { r: Rig } = $props();

  const y = $derived(r.L + Math.sin(r.t * 2.1) * 1.6);
  const body = $derived.by(() => {
    const top = y - 8;
    const bot = y + 30;
    const ph = r.t * (r.kick > 0.3 ? 7 : 3.4);
    let d = `M-16 ${bot.toFixed(2)}V${top.toFixed(2)}A16 16 0 0 1 16 ${top.toFixed(2)}V${bot.toFixed(2)}`;
    const n = 6;
    for (let i = 1; i <= n; i++) {
      const x0 = 16 - ((i - 0.5) * 32) / n;
      const x1 = 16 - (i * 32) / n;
      const lift = i % 2 ? 5 + Math.sin(ph + i) * 1.6 : 0;
      d += `Q${x0.toFixed(2)} ${(bot - lift + 1.5).toFixed(2)} ${x1.toFixed(2)} ${(bot - (i % 2 ? 0 : Math.sin(ph + i) * 1.2)).toFixed(2)}`;
    }
    return d + "Z";
  });
  const armA = $derived(r.wing > 0.05 ? -50 * r.wing + Math.sin(r.t * 12) * 18 * r.wing : Math.sin(r.t * 2.1 + 1) * 8);
</script>

<g transform="rotate({armA} -15 {y + 14})">
  <ellipse cx="-18.5" cy={y + 15} rx="4.6" ry="3.2" fill="#f4f2ff" stroke="rgba(150,130,230,0.45)" stroke-width="0.8" />
</g>
<g transform="rotate({-armA} 15 {y + 14})">
  <ellipse cx="18.5" cy={y + 15} rx="4.6" ry="3.2" fill="#f4f2ff" stroke="rgba(150,130,230,0.45)" stroke-width="0.8" />
</g>
<path d={body} fill="#f6f4ff" stroke="rgba(150,130,230,0.5)" stroke-width="0.9" />
<path d="M-11 {y - 6}A12 12 0 0 1 -2 {y - 15}" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" opacity="0.8" />

<Face x={0} y={y + 8} gap={11.6} size={3.5} look={r.look} open={r.open} mood={r.mood} style="dark" />
<ellipse cx="-9.6" cy={y + 13} rx="2.6" ry="1.5" fill="#ff9fc4" opacity="0.6" />
<ellipse cx="9.6" cy={y + 13} rx="2.6" ry="1.5" fill="#ff9fc4" opacity="0.6" />
{#if r.mood === "surprised" || r.kick > 0.5}
  <ellipse cx="0" cy={y + 16} rx="2.6" ry="3.2" fill="#2a2240" />
{:else if r.mood === "happy" || r.mood === "love"}
  <path d="M-3 {y + 13.6}Q0 {y + 17} 3 {y + 13.6}" fill="#2a2240" />
{:else}
  <ellipse cx="0" cy={y + 14.6} rx="1.5" ry="1.7" fill="#2a2240" />
{/if}
