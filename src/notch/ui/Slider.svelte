<script lang="ts">
  // Penggeser tebal ala Pusat Kontrol macOS.
  import { store } from "../state.svelte";

  let {
    value,
    label,
    color = "var(--slider)",
    disabled = false,
    oninput,
  }: {
    value: number;
    label: string;
    color?: string;
    disabled?: boolean;
    oninput: (v: number) => void;
  } = $props();

  let el: HTMLDivElement | undefined = $state();
  let dragging = false;

  const set = (v: number) => {
    const n = Math.round(Math.min(100, Math.max(0, v)));
    if (n !== value) oninput(n);
  };
  function at(e: PointerEvent) {
    const r = el!.getBoundingClientRect();
    set(((e.clientX - r.left) / r.width) * 100);
  }
  function down(e: PointerEvent) {
    if (disabled || e.button !== 0) return;
    dragging = true;
    store.sliding = true;
    el!.setPointerCapture(e.pointerId);
    at(e);
  }
  function move(e: PointerEvent) {
    if (dragging) at(e);
  }
  function up() {
    dragging = false;
    store.sliding = false;
  }
  function key(e: KeyboardEvent) {
    const step = e.key === "ArrowRight" || e.key === "ArrowUp" ? 5 : e.key === "ArrowLeft" || e.key === "ArrowDown" ? -5 : 0;
    if (!step || disabled) return;
    e.preventDefault();
    e.stopPropagation();
    set(value + step);
  }
  function wheel(e: WheelEvent) {
    // Geser ke samping tetap untuk pindah halaman.
    if (disabled || Math.abs(e.deltaX) > Math.abs(e.deltaY) || !e.deltaY) return;
    e.preventDefault();
    e.stopPropagation();
    set(value + (e.deltaY < 0 ? 4 : -4));
  }
</script>

<div
  bind:this={el}
  class="slider"
  class:disabled
  role="slider"
  tabindex={disabled ? -1 : 0}
  aria-label={label}
  aria-valuemin="0"
  aria-valuemax="100"
  aria-valuenow={value}
  aria-disabled={disabled}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  onlostpointercapture={up}
  onkeydown={key}
  onwheel={wheel}
>
  <span class="fill" style:width="calc(30px + (100% - 30px) * {value / 100})" style:background={color}><i></i></span>
</div>

<style>
  .slider {
    position: relative;
    flex: 1;
    height: 30px;
    border-radius: 15px;
    background: rgb(var(--ink) / 0.12);
    overflow: hidden;
    cursor: pointer;
    touch-action: none;
    outline: none;
  }
  .slider:focus-visible {
    box-shadow: 0 0 0 2px var(--accent);
  }
  .slider.disabled {
    opacity: 0.4;
    cursor: default;
  }
  .fill {
    position: absolute;
    inset: 0 auto 0 0;
    border-radius: 15px;
    transition: width 0.12s ease-out;
  }
  /* Tanda pegangan di ujung isian. */
  i {
    position: absolute;
    right: 8px;
    top: 8px;
    width: 3px;
    height: 14px;
    border-radius: 2px;
    background: rgb(0 0 0 / 0.22);
  }
</style>
