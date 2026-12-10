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
  const lid = $derived(mood === "focus" ? 0.55 : mood === "think" ? 0.8 : 1);
  const ink = $derived(style === "glow" ? color : "#1b1b22");

  function heart(cx: number, cy: number, k: number) {
    return `M${cx} ${cy + 4 * k}C${cx - 7 * k} ${cy - 1 * k} ${cx - 4 * k} ${cy - 7 * k} ${cx} ${cy - 3 * k}C${cx + 4 * k} ${cy - 7 * k} ${cx + 7 * k} ${cy - 1 * k} ${cx} ${cy + 4 * k}Z`;
  }
  const arcUp = (cx: number, cy: number, w: number) => `M${cx - w} ${cy + w * 0.45}Q${cx} ${cy - w * 0.9} ${cx + w} ${cy + w * 0.45}`;
  const arcDown = (cx: number, cy: number, w: number) => `M${cx - w} ${cy - w * 0.2}Q${cx} ${cy + w * 0.75} ${cx + w} ${cy - w * 0.2}`;

  const eyes = $derived([-1, 1].map((side) => ({ side, cx: x + (side * gap) / 2, cy: y })));
</script>

{#each eyes as e (e.side)}
  {@const closedArc = happy || (mood === "wink" && e.side === -1)}
  {#if love}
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
{/each}
