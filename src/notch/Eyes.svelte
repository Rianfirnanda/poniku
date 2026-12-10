<script lang="ts">
  // Sepasang mata kecil yang hidup: berkedip, melirik ke kursor, dan berubah ekspresi
  // mengikuti apa yang sedang terjadi (musik, fokus, malam hari, notifikasi, Tanya).
  import { onMount } from "svelte";
  import { Phys } from "./spring.svelte";
  import { store, react } from "./state.svelte";
  import { askState } from "./panels/askState.svelte";
  import { eyesCursor, watchCursor } from "./eyesCursor.svelte";

  let { size = 11, poke = true }: { size?: number; poke?: boolean } = $props();

  const ew = $derived(Math.round(size * 0.62));
  const eh = $derived(size);
  const gap = $derived(Math.round(size * 0.62));
  const padX = 5;
  const padY = 4;
  const W = $derived(ew * 2 + gap + padX * 2);
  const H = $derived(eh + padY * 2);

  const LX = new Phys(0, 260, 24, 0.002);
  const LY = new Phys(0, 260, 24, 0.002);
  const OPEN = new Phys(1, 1400, 55, 0.004);
  const LID = new Phys(1, 120, 16, 0.003);
  const HAP = new Phys(0, 220, 19, 0.003);
  const WINK = new Phys(0, 600, 34, 0.003);
  const HEART = new Phys(0, 220, 17, 0.003);
  const SC = new Phys(1, 320, 13, 0.002);

  const playing = $derived(!!store.media?.present && store.media.playing);
  const hour = $derived(new Date(store.now).getHours());
  const mood = $derived.by(() => {
    if (store.react) return store.react.kind;
    if (askState.busy) return "think";
    if (store.pomo.running || store.timer.running || store.stopwatch.running) return "focus";
    if (playing) return "vibe";
    if (hour >= 23 || hour < 5) return "sleepy";
    return "idle";
  });

  // Senyum singkat berkala saat musik diputar.
  let squint = $state(false);

  $effect(() => {
    const m = mood;
    SC.target = m === "surprised" ? 1.25 : 1;
    LID.target = m === "sleepy" ? 0.3 : m === "focus" ? 0.6 : m === "think" ? 0.85 : 1;
    HAP.target = m === "happy" || (m === "vibe" && squint) ? 1 : 0;
    WINK.target = m === "wink" ? 1 : 0;
    HEART.target = m === "love" ? 1 : 0;
  });

  let svg: SVGSVGElement | undefined = $state();
  let saccade = $state({ x: 0, y: 0 });

  // Arah pandang: ikuti kursor bila baru bergerak, selain itu melirik ke sana kemari.
  $effect(() => {
    const m = mood;
    let tx = saccade.x;
    let ty = saccade.y;
    if (m === "think") {
      tx = 0.75;
      ty = -0.85;
    } else if (m === "sleepy") {
      tx = saccade.x * 0.3;
      ty = 0.45;
    } else if (svg && store.now - eyesCursor.movedAt < 3500 && eyesCursor.x >= -5000) {
      const r = svg.getBoundingClientRect();
      if (r.width > 0) {
        const dx = eyesCursor.x - (r.left + r.width / 2);
        const dy = eyesCursor.y - (r.top + r.height / 2);
        tx = Math.max(-1, Math.min(1, dx / 260));
        ty = Math.max(-1, Math.min(1, dy / 150));
      }
    }
    if (m === "surprised") ty = Math.min(ty, -0.25);
    LX.target = tx;
    LY.target = ty;
  });

  function blink(twice = false) {
    OPEN.target = 0;
    setTimeout(() => {
      OPEN.target = 1;
      if (twice) setTimeout(() => blink(false), 170);
    }, mood === "sleepy" ? 260 : 85);
  }

  function onPoke() {
    if (!poke) return;
    const order = ["happy", "wink", "love", "surprised"] as const;
    const cur = store.react?.kind;
    const i = cur ? (order.indexOf(cur) + 1) % order.length : 0;
    react(order[i], 1800);
  }

  onMount(() => {
    const stop = watchCursor();
    let alive = true;
    let bt: ReturnType<typeof setTimeout>;
    let st: ReturnType<typeof setTimeout>;
    let qt: ReturnType<typeof setTimeout>;
    const nextBlink = () => {
      const slow = mood === "sleepy";
      bt = setTimeout(
        () => {
          if (!alive) return;
          if (!store.settings.reduceMotion) blink(!slow && Math.random() < 0.2);
          nextBlink();
        },
        (slow ? 1800 : 2300) + Math.random() * 3400,
      );
    };
    const nextSaccade = () => {
      st = setTimeout(
        () => {
          if (!alive) return;
          const center = Math.random() < 0.35;
          saccade = center ? { x: 0, y: 0 } : { x: Math.random() * 1.6 - 0.8, y: Math.random() * 1.0 - 0.5 };
          nextSaccade();
        },
        1300 + Math.random() * 2200,
      );
    };
    const nextSquint = () => {
      qt = setTimeout(
        () => {
          if (!alive) return;
          if (mood === "vibe") {
            squint = true;
            setTimeout(() => (squint = false), 1300);
          }
          nextSquint();
        },
        3500 + Math.random() * 3000,
      );
    };
    nextBlink();
    nextSaccade();
    nextSquint();
    return () => {
      alive = false;
      clearTimeout(bt);
      clearTimeout(st);
      clearTimeout(qt);
      stop();
    };
  });

  function eye(side: -1 | 1) {
    const s = SC.x;
    const cx = W / 2 + side * (gap / 2 + ew / 2) + LX.x * ew * 0.5;
    const cy = H / 2 + LY.x * eh * 0.2;
    const hap = Math.max(HAP.x, side === -1 ? WINK.x : 0);
    const shut = Math.min(1, Math.max(0, hap));
    const w = ew * s;
    const h = Math.max(1.4, eh * s * OPEN.x * LID.x * (1 - 0.88 * shut));
    // Kelopak bawah: mata kantuk/fokus tetap menempel ke garis bawah, bukan mengecil ke tengah.
    const bottom = cy + (eh * s) / 2;
    const y = LID.x < 0.98 ? bottom - h : cy - h / 2;
    const arcW = ew * 0.62;
    const arc = `M${cx - arcW} ${cy + eh * 0.14}Q${cx} ${cy - eh * 0.5} ${cx + arcW} ${cy + eh * 0.14}`;
    const k = (ew * 1.15) / 10;
    const heart = `M${cx} ${cy + 4 * k}C${cx - 7 * k} ${cy - 1 * k} ${cx - 4 * k} ${cy - 7 * k} ${cx} ${cy - 3 * k}C${cx + 4 * k} ${cy - 7 * k} ${cx + 7 * k} ${cy - 1 * k} ${cx} ${cy + 4 * k}Z`;
    return { x: cx - w / 2, y, w, h, rx: Math.min(w / 2, h / 2), arc, heart, hap: shut, heartA: HEART.x };
  }

  const L = $derived(eye(-1));
  const R = $derived(eye(1));
</script>

{#if store.settings.eyes}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <svg
    bind:this={svg}
    class="eyes"
    class:vibe={mood === "vibe" && !store.settings.reduceMotion}
    class:poke
    width={W}
    height={H}
    viewBox="0 0 {W} {H}"
    aria-hidden="true"
    onclick={onPoke}
  >
    {#each [L, R] as e, i (i)}
      <rect
        x={e.x}
        y={e.y}
        width={e.w}
        height={e.h}
        rx={e.rx}
        opacity={(1 - e.hap * 0.95) * (1 - e.heartA)}
        class="pill"
      />
      {#if e.hap > 0.02}
        <path d={e.arc} class="arc" stroke-width={Math.max(1.6, ew * 0.42)} opacity={e.hap * (1 - e.heartA)} />
      {/if}
      {#if e.heartA > 0.02}
        <path d={e.heart} class="heart" opacity={e.heartA} transform-origin="{e.x + e.w / 2} {H / 2}" style:scale={0.6 + 0.4 * e.heartA} />
      {/if}
    {/each}
  </svg>
  {#if mood === "sleepy" && size >= 10 && !store.settings.reduceMotion}
    <span class="zzz" aria-hidden="true"><i>z</i><i>z</i></span>
  {/if}
{/if}

<style>
  .eyes {
    display: block;
    flex: none;
    overflow: visible;
    filter: drop-shadow(0 0 3px color-mix(in srgb, var(--accent) 55%, transparent));
  }
  .eyes.poke {
    cursor: pointer;
  }
  .eyes.vibe {
    animation: bob 0.62s ease-in-out infinite alternate;
  }
  @keyframes bob {
    from {
      transform: translateY(-0.8px) rotate(-3deg);
    }
    to {
      transform: translateY(0.8px) rotate(3deg);
    }
  }
  .pill {
    fill: #fff;
  }
  .arc {
    fill: none;
    stroke: #fff;
    stroke-linecap: round;
  }
  .heart {
    fill: #ff5c8a;
  }
  .zzz {
    position: relative;
    width: 0;
    height: 0;
    align-self: flex-start;
  }
  .zzz i {
    position: absolute;
    left: -2px;
    top: -6px;
    font-style: normal;
    font-size: 8px;
    font-weight: 700;
    color: rgba(255, 255, 255, 0.7);
    animation: z 2.6s ease-out infinite;
    opacity: 0;
  }
  .zzz i:nth-child(2) {
    animation-delay: 1.3s;
  }
  @keyframes z {
    0% {
      opacity: 0;
      transform: translate(0, 6px) scale(0.6);
    }
    25% {
      opacity: 0.9;
    }
    100% {
      opacity: 0;
      transform: translate(7px, -6px) scale(1.15);
    }
  }
</style>
