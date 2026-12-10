<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import Minus from "@lucide/svelte/icons/minus";
  import Plus from "@lucide/svelte/icons/plus";
  let {
    value = $bindable(0),
    min,
    max,
    suffix = "",
    onchange,
  }: { value?: number; min: number; max: number; suffix?: string; onchange?: (v: number) => void } = $props();

  function set(v: number) {
    value = Math.min(max, Math.max(min, v));
    onchange?.(value);
  }
</script>

<div class="stepper">
  <button aria-label={tr("Kurangi")} disabled={value <= min} onclick={() => set(value - 1)}><Minus size={12} strokeWidth={2.5} /></button>
  <span class="v tnum">{value > 0 && min < 0 ? "+" : ""}{value}{suffix}</span>
  <button aria-label={tr("Tambah")} disabled={value >= max} onclick={() => set(value + 1)}><Plus size={12} strokeWidth={2.5} /></button>
</div>

<style>
  .stepper {
    display: flex;
    align-items: center;
    height: 26px;
    border-radius: 7px;
    background: var(--fill-2);
  }
  button {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 7px;
    color: var(--text);
  }
  button:hover {
    background: var(--fill);
  }
  button:disabled {
    opacity: 0.35;
  }
  .v {
    min-width: 54px;
    text-align: center;
    font-size: 12.5px;
    font-weight: 550;
  }
</style>
