<script lang="ts">
  // Contoh kecil bentuk mata untuk pilihan di Pengaturan.
  import type { EyeStyle } from "../lib/settings";
  let { kind }: { kind: EyeStyle } = $props();
</script>

<svg viewBox="0 0 44 22" width="44" height="22" aria-hidden="true">
  <rect x="0" y="0" width="44" height="22" rx="11" fill="#000" />
  {#each [15, 29] as cx (cx)}
    {#if kind === "pill"}
      <rect x={cx - 3} y="6" width="6" height="10" rx="3" fill="#fff" />
    {:else if kind === "round"}
      <circle {cx} cy="11" r="4.6" fill="#fff" />
      <circle cx={cx + 0.8} cy="11.4" r="2.2" fill="#0b0b0f" />
    {:else if kind === "anime"}
      <rect x={cx - 4} y="5" width="8" height="12" rx="4" fill="var(--accent)" />
      <circle cx={cx - 1.4} cy="8.4" r="1.6" fill="#fff" />
      <circle cx={cx + 1.4} cy="13.6" r="0.8" fill="#fff" opacity="0.8" />
    {:else if kind === "dot"}
      <circle {cx} cy="11" r="3" fill="#fff" />
    {:else}
      <rect x={cx - 5} y="9.5" width="10" height="3.4" rx="1.7" fill="#fff" />
    {/if}
  {/each}
</svg>

<style>
  svg {
    display: block;
    filter: drop-shadow(0 0 2px color-mix(in srgb, var(--accent) 40%, transparent));
  }
</style>
