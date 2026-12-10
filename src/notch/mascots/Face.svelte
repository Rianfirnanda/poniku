<svelte:options namespace="svg" />

<script lang="ts">
  // Sepasang mata untuk maskot: melirik, berkedip, dan berubah bentuk mengikuti suasana.
  import type { Mood } from "../mood";

  let {
    x = 0,
    y = 0,
    gap = 12,
    size = 3.4,
    look = { x: 0, y: 0 },
    open = 1,
    mood = "idle" as Mood,
    style = "dark" as "dark" | "white" | "glow",
    color = "#1b1b22",
  }: {
    x?: number;
    y?: number;
    gap?: number;
    size?: number;
    look?: { x: number; y: number };
    open?: number;
    mood?: Mood;
    style?: "dark" | "white" | "glow";
    color?: string;
  } = $props();

  const happy = $derived(mood === "happy");
  const love = $derived(mood === "love");
  const sleepy = $derived(mood === "sleepy");
  const s = $derived(mood === "surprised" ? size * 1.28 : size);
  const lid = $derived(
    mood === "focus" ? 0.55 : mood === "bored" ? 0.5 : mood === "sad" ? 0.8 : mood === "think" ? 0.8 : 1,
  );
  const ink = $derived(style === "glow" ? color : "#1b1b22");
  // Alis dan garis wajah: gelap di badan terang, terang di badan gelap.
  const browInk = $derived(style === "glow" ? color : style === "white" ? "#fff" : "#1b1b22");
  const dizzy = $derived(mood === "dizzy");
  const brows = $derived(mood === "angry" || mood === "sad" || mood === "confused");

  function spiral(cx: number, cy: number, r: number) {
    let d = "";
    for (let i = 0; i <= 24; i++) {
      const t = i / 24;
      const a = t * 2.3 * Math.PI * 2;
      d += `${i ? "L" : "M"}${(cx + Math.cos(a) * r * t).toFixed(2)} ${(cy + Math.sin(a) * r * t).toFixed(2)}`;
    }
    return d;
  }
  function brow(cx: number, cy: number, side: number) {
    const outer = cx + side * s * 1.15;
    const inner = cx - side * s * 0.95;
    const hi = cy - s * 2.05;
    const lo = cy - s * 1.35;
    if (mood === "angry") return `M${outer} ${hi}L${inner} ${lo}`;
    if (mood === "sad") return `M${outer} ${lo}L${inner} ${hi}`;
    // Bingung: satu alis terangkat.
    return side === 1 ? `M${outer} ${hi - s * 0.4}Q${cx} ${hi - s * 0.9} ${inner} ${hi}` : `M${outer} ${lo}L${inner} ${lo}`;
  }

  function heart(cx: number, cy: number, k: number) {
    return `M${cx} ${cy + 4 * k}C${cx - 7 * k} ${cy - 1 * k} ${cx - 4 * k} ${cy - 7 * k} ${cx} ${cy - 3 * k}C${cx + 4 * k} ${cy - 7 * k} ${cx + 7 * k} ${cy - 1 * k} ${cx} ${cy + 4 * k}Z`;
  }
  const arcUp = (cx: number, cy: number, w: number) => `M${cx - w} ${cy + w * 0.45}Q${cx} ${cy - w * 0.9} ${cx + w} ${cy + w * 0.45}`;
  const arcDown = (cx: number, cy: number, w: number) => `M${cx - w} ${cy - w * 0.2}Q${cx} ${cy + w * 0.75} ${cx + w} ${cy - w * 0.2}`;

  const eyes = $derived([-1, 1].map((side) => ({ side, cx: x + (side * gap) / 2, cy: y })));
  // Bingung: mata kiri menyipit, kanan membesar.
  const scaleFor = (side: number) => (mood === "confused" ? (side === -1 ? 0.72 : 1.15) : 1);
</script>

{#each eyes as e (e.side)}
  {@const closedArc = happy || (mood === "wink" && e.side === -1)}
  {#if brows}
    <path d={brow(e.cx, e.cy, e.side)} fill="none" stroke={browInk} stroke-width={Math.max(1.1, s * 0.38)} stroke-linecap="round" />
  {/if}
  {@const k = scaleFor(e.side)}
  <g transform="translate({e.cx} {e.cy}) scale({k}) translate({-e.cx} {-e.cy})">
    {#if dizzy}
      <path d={spiral(e.cx, e.cy, s * 1.05)} fill="none" stroke={style === "white" ? "#fff" : ink} stroke-width={Math.max(1, s * 0.32)} stroke-linecap="round" class="spin" style:transform-origin="{e.cx}px {e.cy}px" />
    {:else if love}
      <path d={heart(e.cx, e.cy, s * 0.36)} fill="#ff4f86" />
    {:else if closedArc}
      <path d={arcUp(e.cx, e.cy, s * 0.95)} fill="none" stroke={ink} stroke-width={Math.max(1.3, s * 0.5)} stroke-linecap="round" />
    {:else if sleepy || open < 0.12}
      <path d={arcDown(e.cx, e.cy, s * 0.9)} fill="none" stroke={ink} stroke-width={Math.max(1.2, s * 0.42)} stroke-linecap="round" />
    {:else if style === "white"}
      {@const ry = s * open * lid}
      <ellipse cx={e.cx} cy={e.cy + (s - ry) * 0.5} rx={s} ry={ry} fill="#fff" />
      <circle cx={e.cx + look.x * s * 0.42} cy={e.cy + look.y * s * 0.32 + (s - ry) * 0.5} r={Math.min(s * 0.56, ry)} fill="#1b1b22" />
      <circle cx={e.cx + look.x * s * 0.42 - s * 0.18} cy={e.cy + look.y * s * 0.32 - s * 0.2 + (s - ry) * 0.5} r={s * 0.17} fill="#fff" opacity={ry > s * 0.4 ? 1 : 0} />
    {:else if style === "glow"}
      {@const h = Math.max(1.2, s * 2 * open * lid)}
      <rect x={e.cx - s * 0.62 + look.x * s * 0.5} y={e.cy - h / 2 + look.y * s * 0.35} width={s * 1.24} height={h} rx={Math.min(s * 0.62, h / 2)} fill={color} />
    {:else}
      {@const ry = s * open * lid}
      <ellipse cx={e.cx + look.x * s * 0.3} cy={e.cy + look.y * s * 0.25 + (s - ry) * 0.5} rx={s * 0.92} ry={ry} fill="#1b1b22" />
      {#if ry > s * 0.45}
        <circle cx={e.cx + look.x * s * 0.5 - s * 0.28} cy={e.cy + look.y * s * 0.35 - s * 0.32} r={s * 0.34} fill="#fff" />
        <circle cx={e.cx + look.x * s * 0.5 + s * 0.3} cy={e.cy + look.y * s * 0.35 + s * 0.3} r={s * 0.14} fill="#fff" opacity="0.8" />
      {/if}
    {/if}
  </g>
{/each}

<style>
  .spin {
    animation: face-spin 0.9s linear infinite;
  }
  @keyframes face-spin {
    to {
      rotate: 360deg;
    }
  }
</style>
