<script lang="ts">
  // Indikator singkat saat volume, kecerahan, atau mikrofon berubah.
  import { tr } from "../lib/i18n.svelte";
  import Volume2 from "@lucide/svelte/icons/volume-2";
  import Volume1 from "@lucide/svelte/icons/volume-1";
  import VolumeX from "@lucide/svelte/icons/volume-x";
  import Sun from "@lucide/svelte/icons/sun";
  import Mic from "@lucide/svelte/icons/mic";
  import MicOff from "@lucide/svelte/icons/mic-off";
  import type { Osd } from "./state.svelte";

  let { o }: { o: Osd } = $props();

  const silent = $derived(o.kind === "volume" && (o.muted || o.value === 0));
  const Icon = $derived(
    o.kind === "brightness" ? Sun : o.kind === "mic" ? (o.muted ? MicOff : Mic) : silent ? VolumeX : o.value < 45 ? Volume1 : Volume2,
  );
</script>

<div class="osd" data-kind={o.kind} class:off={o.muted}>
  <span class="icon"><Icon size={17} strokeWidth={2.3} /></span>
  {#if o.kind === "mic"}
    <span class="word">{o.muted ? tr("Mikrofon dimatikan") : tr("Mikrofon aktif")}</span>
  {:else}
    <span class="track"><span class="fill" style:width="{silent ? 0 : o.value}%"></span></span>
    <span class="num tnum">{silent ? 0 : o.value}</span>
  {/if}
</div>

<style>
  .osd {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 44px;
    padding: 0 20px 4px;
  }
  .icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 20px;
    color: var(--text);
  }
  [data-kind="brightness"] .icon {
    color: #ffd60a;
  }
  [data-kind="mic"] .icon {
    color: var(--green);
  }
  [data-kind="mic"].off .icon {
    color: var(--red);
  }
  .track {
    flex: 1;
    height: 6px;
    border-radius: 3px;
    background: rgb(var(--ink) / 0.16);
    overflow: hidden;
  }
  .fill {
    display: block;
    height: 100%;
    border-radius: 3px;
    background: rgb(var(--ink));
    transition: width 0.15s ease-out;
  }
  [data-kind="brightness"] .fill {
    background: #ffd60a;
  }
  .num {
    flex: none;
    min-width: 24px;
    text-align: right;
    font-size: 12.5px;
    font-weight: 650;
  }
  .word {
    flex: 1;
    text-align: center;
    padding-right: 32px;
    font-size: 13px;
    font-weight: 600;
  }
</style>
