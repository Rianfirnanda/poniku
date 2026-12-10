<svelte:options namespace="svg" />

<script lang="ts">
  // Kucing oranye yang berpegangan di tepi bawah poni dengan kedua kaki depannya.
  import Face from "./Face.svelte";
  import type { Rig } from "./rig";

  let { r }: { r: Rig } = $props();
  const uid = $props.id();

  // Ekor berayun pelan, lebih cepat saat disentuh, dan tertinggal saat badan berayun.
  const tail = $derived.by(() => {
    const speed = r.hover ? 5.5 : r.kick > 0.3 ? 3.6 : 1.5;
    const phi = Math.sin(r.t * speed) * (r.hover ? 0.6 : 0.38) - r.spin * 0.25;
    const tx = 18 + Math.sin(phi) * 9;
    const ty = 31 - Math.cos(phi) * 5;
    return `M6 47C17 53 25 44 ${tx.toFixed(2)} ${ty.toFixed(2)}`;
  });
  const kickA = $derived(Math.sin(r.t * 9) * r.kick * 1.8);
</script>

<defs>
  <linearGradient id="cat-fur-{uid}" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#ffc27f" />
    <stop offset="1" stop-color="#f0893b" />
  </linearGradient>
</defs>

<!-- Ekor -->
<path d={tail} fill="none" stroke="#f0893b" stroke-width="4.6" stroke-linecap="round" />

<!-- Badan dan kaki belakang -->
<ellipse cx="-5.6" cy={51.5 + kickA} rx="3.7" ry="3.1" fill="#f5a259" />
<ellipse cx="5.6" cy={51.5 - kickA} rx="3.7" ry="3.1" fill="#f5a259" />
<ellipse cx="0" cy="40" rx="10.6" ry="11.4" fill="url(#cat-fur-{uid})" />
<ellipse cx="0" cy="43" rx="6" ry="7" fill="#fff1e0" />

<!-- Lengan ke atas, berpegangan di tepi -->
<path d="M-12.6 3.5L-11 24" stroke="#f39a4b" stroke-width="6.4" stroke-linecap="round" />
<path d="M12.6 3.5L11 24" stroke="#f39a4b" stroke-width="6.4" stroke-linecap="round" />

<!-- Telinga -->
<path d="M-13 13L-9.5 3.2L-3.8 10Z" fill="#f39a4b" />
<path d="M13 13L9.5 3.2L3.8 10Z" fill="#f39a4b" />
<path d="M-10.8 11L-9.3 6L-6.4 9.6Z" fill="#ff9fb2" />
<path d="M10.8 11L9.3 6L6.4 9.6Z" fill="#ff9fb2" />

<!-- Kepala -->
<ellipse cx="0" cy="19" rx="14.6" ry="12.6" fill="url(#cat-fur-{uid})" />
<g stroke="#d76d22" stroke-width="1.3" stroke-linecap="round">
  <path d="M0 8.2V11.6" />
  <path d="M-3.6 8.9L-3.1 11.6" />
  <path d="M3.6 8.9L3.1 11.6" />
</g>
<Face x={0} y={18} gap={11.4} size={3.3} look={r.look} open={r.open} mood={r.mood} style="dark" />
<ellipse cx="-9.2" cy="23.6" rx="2.3" ry="1.3" fill="#ff8fa6" opacity="0.5" />
<ellipse cx="9.2" cy="23.6" rx="2.3" ry="1.3" fill="#ff8fa6" opacity="0.5" />
<ellipse cx="0" cy="25.2" rx="6.6" ry="4.4" fill="#fff3e6" />
<path d="M-1.7 22.7H1.7L0 24.5Z" fill="#ff7f9a" />
{#if r.mood === "surprised"}
  <ellipse cx="0" cy="27" rx="1.5" ry="1.8" fill="#8a4a20" />
{:else}
  <path d="M-2.7 25.7Q-1.35 27.2 0 25.5Q1.35 27.2 2.7 25.7" fill="none" stroke="#8a4a20" stroke-width="0.9" stroke-linecap="round" />
{/if}
<g stroke="rgba(255,255,255,0.8)" stroke-width="0.7" stroke-linecap="round">
  <path d="M-6.4 24.4L-15 23" />
  <path d="M-6.4 26L-15 27.2" />
  <path d="M6.4 24.4L15 23" />
  <path d="M6.4 26L15 27.2" />
</g>

<!-- Telapak di tepi poni -->
<ellipse cx="-12.6" cy="2.6" rx="4.8" ry="3.5" fill="#ffb877" />
<ellipse cx="12.6" cy="2.6" rx="4.8" ry="3.5" fill="#ffb877" />
<g stroke="#e0883e" stroke-width="0.8" stroke-linecap="round">
  <path d="M-14.2 4.6V5.8" /><path d="M-12.6 4.9V6.1" /><path d="M-11 4.6V5.8" />
  <path d="M14.2 4.6V5.8" /><path d="M12.6 4.9V6.1" /><path d="M11 4.6V5.8" />
</g>
