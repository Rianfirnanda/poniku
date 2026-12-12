<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  // Pengendali maskot: ayunan bandul yang ikut terdorong saat poni bergerak, ditarik dengan mouse,
  // disapa dengan klik, dan bereaksi mengikuti suasana (musik, fokus, malam, notifikasi).
  import { onMount } from "svelte";
  import { scale } from "svelte/transition";
  import { backOut } from "svelte/easing";
  import { invoke, listen } from "../../lib/api";
  import { MASCOTS, type Mascot } from "../../lib/settings";
  import { store, react, cycleMascot } from "../state.svelte";
  import { currentMood, nextPoke, type Mood } from "../mood";
  import { eyesCursor, watchCursor } from "../eyesCursor.svelte";
  import { SPECS, type Rig } from "./rig";
  import Spider from "./Spider.svelte";
  import Cat from "./Cat.svelte";
  import Bat from "./Bat.svelte";
  import Robot from "./Robot.svelte";
  import Ghost from "./Ghost.svelte";

  let {
    kind,
    ax,
    ay,
    winW,
    winH,
    paused = false,
  }: { kind: Exclude<Mascot, "eyes" | "none">; ax: number; ay: number; winW: number; winH: number; paused?: boolean } = $props();

  // Sedikit diperbesar dari ukuran gambar aslinya.
  const K = 1.15;
  const base = $derived(SPECS[kind]);
  const spec = $derived({ ...base, hw: base.hw * K, hh: base.hh * K, body: base.body * K });
  const maxTh = $derived(kind === "spider" ? 1.2 : 0.75);

  const G = 1300;
  const DAMP = 1.5;

  let rig = $state<Rig>({ t: 0, look: { x: 0, y: 0 }, open: 1, mood: "idle", hover: false, L: 0, wing: 0, kick: 0, swing: 0, spin: 0 });
  let th = 0;
  let om = 0;
  let L = 0;
  let vL = 0;
  let wing = 0;
  let vWing = 0;
  let kick = 0;
  let vKick = 0;
  let hover = $state(false);
  let dragging = $state(false);
  let pressed = false;
  let bubble = $state<{ text: string; key: number } | null>(null);
  let bubbleTimer: ReturnType<typeof setTimeout> | undefined;
  let actUntil = 0;
  let restL = 24;
  let saccade = { x: 0, y: 0 };
  let blinkUntil = 0;
  let center = $state({ x: 0, y: 0 });

  const reduce = $derived(store.calm);

  function say(text: string, ms = 1700) {
    clearTimeout(bubbleTimer);
    bubble = { text, key: Date.now() };
    bubbleTimer = setTimeout(() => (bubble = null), ms);
  }

  // Suasana yang ditampilkan: kelelawar tidur di siang hari dan bangun di malam hari.
  const MOOD_SAYS: Partial<Record<Mood, string>> = {
    angry: "Hei, sudah!",
    dizzy: "Pusing...",
  };

  function shownMood(base: Mood, t: number): Mood {
    const acting = t < actUntil;
    if (kind === "bat") {
      if (base === "sleepy") return hover || acting ? "surprised" : "idle";
      if (base === "idle" && !hover && !acting) return "sleepy";
    }
    if (hover && (base === "idle" || base === "vibe" || base === "focus")) {
      if (kind === "cat" || kind === "robot") return "happy";
      if (kind === "ghost") return "idle";
    }
    return base;
  }

  function poke() {
    const k = nextPoke();
    react(k, 1800);
    const t = rig.t;
    actUntil = t + 1.5;
    const dir = Math.random() < 0.5 ? -1 : 1;
    if (kind === "spider") {
      vL += 280;
      om += dir * 1.6;
    } else if (kind === "ghost") {
      vL += 160;
    } else {
      om += dir * (kind === "cat" ? 3 : 2);
    }
    const lines = spec.says;
    say(tr(MOOD_SAYS[k] ?? lines[Math.floor(Math.random() * lines.length)]));
  }

  function nextMascot() {
    cycleMascot();
  }

  // Seret: badan mengikuti kursor, lalu berayun saat dilepas.
  let start = { x: 0, y: 0 };
  let lastTh = 0;
  let lastT = 0;
  function onDown(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    pressed = true;
    start = { x: e.clientX, y: e.clientY };
    lastTh = th;
    lastT = performance.now();
    try {
      (e.currentTarget as Element).setPointerCapture(e.pointerId);
    } catch {
      /* penunjuk tiruan tidak bisa ditangkap */
    }
    invoke("set_mascot_rect", { rect: { x: 0, y: 0, w: winW, h: winH } }).catch(() => {});
  }
  function onMove(e: PointerEvent) {
    if (!pressed) return;
    const dx0 = e.clientX - start.x;
    const dy0 = e.clientY - start.y;
    if (!dragging && Math.hypot(dx0, dy0) < 4) return;
    dragging = true;
    const dx = e.clientX - ax;
    const dy = Math.max(4, e.clientY - ay);
    const dist = Math.hypot(dx, dy);
    const nt = Math.max(-maxTh, Math.min(maxTh, Math.atan2(-dx, dy)));
    const now = performance.now();
    const dt = Math.max(0.008, (now - lastT) / 1000);
    om = om * 0.4 + ((nt - lastTh) / dt) * 0.6;
    lastTh = nt;
    lastT = now;
    th = nt;
    if (kind === "spider") {
      L = Math.max(4, Math.min(150, (dist - spec.body) / K));
      vL = 0;
    } else if (kind === "ghost") {
      L = Math.max(-14, Math.min(30, (dy - spec.body) / K));
      vL = 0;
    }
  }
  function onUp(e: PointerEvent) {
    if (!pressed) return;
    pressed = false;
    try {
      (e.currentTarget as Element).releasePointerCapture(e.pointerId);
    } catch {
      /* penunjuk tiruan */
    }
    if (!dragging) poke();
    else {
      // Dilempar keras membuat pusing.
      if (Math.abs(om) > 5.5) {
        react("dizzy", 2400);
        say(tr(MOOD_SAYS.dizzy!));
        actUntil = rig.t + 2;
      }
      om = Math.max(-9, Math.min(9, om));
    }
    dragging = false;
    lastSent = "";
  }
  function onContext(e: MouseEvent) {
    e.preventDefault();
    nextMascot();
  }

  let lastSent = "";
  let lastSentAt = 0;
  function sendRect(cx: number, cy: number) {
    if (dragging || pressed) return;
    const top = Math.max(ay, cy - spec.hh);
    const rect = { x: Math.round(cx - spec.hw), y: Math.round(top), w: spec.hw * 2, h: Math.round(cy + spec.hh - top) };
    const key = `${rect.x},${rect.y},${rect.w},${rect.h}`;
    const now = performance.now();
    if (key === lastSent || now - lastSentAt < 40) return;
    lastSent = key;
    lastSentAt = now;
    invoke("set_mascot_rect", { rect }).catch(() => {});
  }

  // Selama poni menyingkir maskot tidak terlihat: berhenti menggambar dan berhenti memantau kursor.
  let resume: (() => void) | undefined;
  $effect(() => {
    if (paused) return;
    resume?.();
    // Saat laptop sibuk maskot tidak mengikuti kursor, jadi kursornya pun tidak dibaca.
    return store.eco ? undefined : watchCursor();
  });

  onMount(() => {
    let raf = 0;
    let prev = performance.now();
    let pax = ax;
    let pay = ay;
    let vax = 0;
    let vay = 0;
    let t = 0;
    let alive = true;
    let off: (() => void) | undefined;
    listen<boolean>("mascot-pointer", (e) => {
      hover = e.payload;
      if (e.payload && kind === "ghost") vL -= 60;
    }).then((f) => (alive ? (off = f) : f()));

    // Kedipan acak dan lirikan ke sana kemari.
    let bt: ReturnType<typeof setTimeout>;
    let st: ReturnType<typeof setTimeout>;
    let it: ReturnType<typeof setTimeout>;
    const nextBlink = () => {
      bt = setTimeout(() => {
        blinkUntil = t + 0.13;
        if (Math.random() < 0.2) setTimeout(() => (blinkUntil = t + 0.12), 260);
        nextBlink();
      }, 2200 + Math.random() * 3600);
    };
    const nextSaccade = () => {
      st = setTimeout(() => {
        saccade = Math.random() < 0.35 ? { x: 0, y: 0 } : { x: Math.random() * 1.6 - 0.8, y: Math.random() * 1.2 - 0.6 };
        nextSaccade();
      }, 1200 + Math.random() * 2400);
    };
    // Kebiasaan iseng: laba-laba naik turun, hantu mengintip lebih jauh.
    const nextIdle = () => {
      it = setTimeout(() => {
        if (kind === "spider") restL = restL > 30 ? 20 + Math.random() * 6 : 34 + Math.random() * 22;
        if (kind === "ghost" && !hover) vL += 70;
        nextIdle();
      }, 6000 + Math.random() * 7000);
    };
    nextBlink();
    nextSaccade();
    nextIdle();

    const frame = (now: number) => {
      raf = paused ? 0 : requestAnimationFrame(frame);
      if (document.hidden || paused) {
        prev = now;
        return;
      }
      // Saat tenang cukup 30 gambar per detik supaya ringan.
      const calm =
        !hover &&
        !dragging &&
        !pressed &&
        Math.abs(om) < 0.05 &&
        Math.abs(vL) < 3 &&
        Math.abs(vWing) < 0.05 &&
        Math.abs(vKick) < 0.05 &&
        ax === pax &&
        ay === pay;
      if (calm && now - prev < 30) return;
      const dt = Math.min(1 / 20, Math.max(0.001, (now - prev) / 1000));
      prev = now;
      t += dt;
      const base = currentMood();
      const mood = shownMood(base, t);

      // Percepatan titik gantung (poni yang melebar/menyempit mendorong maskot).
      const nvx = (ax - pax) / dt;
      const nvy = (ay - pay) / dt;
      const accX = Math.max(-25000, Math.min(25000, (nvx - vax) / dt));
      const accY = Math.max(-25000, Math.min(25000, (nvy - vay) / dt));
      vax = nvx;
      vay = nvy;
      pax = ax;
      pay = ay;

      const acting = t < actUntil;
      const vibe = base === "vibe";
      const sleepy = mood === "sleepy";

      if (reduce) {
        th = 0;
        om = 0;
        L = kind === "spider" ? 24 : 0;
      } else if (!dragging) {
        const n = Math.max(1, Math.ceil(dt * 240));
        const h = dt / n;
        for (let i = 0; i < n; i++) {
          if (spec.float) {
            const target = Math.max(-0.35, Math.min(0.35, -vax * 0.0012));
            om += (-70 * (th - target) - 9 * om) * h;
          } else {
            const len = Math.max(12, (kind === "spider" ? L * K : 0) + spec.body);
            const dance = vibe && !sleepy ? Math.sin(t * Math.PI * 1.6) * 2.2 : 0;
            om += (-(G / len) * Math.sin(th) - DAMP * om - ((accX * 0.3) / len) * Math.cos(th) + dance) * h;
          }
          th += om * h;
          if (kind === "spider") {
            const target = sleepy ? 8 : base === "focus" ? 22 : restL;
            vL += (-80 * (L - target) - 5.5 * vL - accY * 0.25) * h;
            L += vL * h;
            if (L < 2) {
              L = 2;
              vL = Math.abs(vL) * 0.3;
            }
          } else if (kind === "ghost") {
            const target = hover ? -13 : acting ? 12 : sleepy ? -6 : 0;
            vL += (-110 * (L - target) - 13 * vL) * h;
            L += vL * h;
          }
        }
        if (Math.abs(th) > maxTh) {
          th = Math.sign(th) * maxTh;
          om *= -0.3;
        }
      }

      // Sayap / lengan dan semangat.
      const wingT =
        kind === "bat" ? (acting ? 1 : hover ? 0.8 : mood === "sleepy" ? 0 : 0.35) : acting || hover ? 1 : 0;
      vWing += (-160 * (wing - wingT) - 15 * vWing) * dt;
      wing = Math.max(0, Math.min(1.1, wing + vWing * dt));
      const kickT = acting ? 1 : vibe ? 0.6 : hover ? 0.35 : 0;
      vKick += (-50 * (kick - kickT) - 11 * vKick) * dt;
      kick = Math.max(0, kick + vKick * dt);

      // Pusat badan di koordinat jendela.
      const d = spec.body + (kind === "spider" || kind === "ghost" ? L * K : 0);
      const cx = ax - d * Math.sin(th);
      const cy = ay + d * Math.cos(th);

      // Arah pandang.
      let lx = saccade.x;
      let ly = saccade.y;
      if (mood === "think") {
        lx = 0.7;
        ly = -0.8;
      } else if (sleepy) {
        lx = 0;
        ly = 0.4;
      } else if (Date.now() - eyesCursor.movedAt < 3500 && eyesCursor.x >= -5000) {
        lx = Math.max(-1, Math.min(1, (eyesCursor.x - cx) / 220));
        ly = Math.max(-1, Math.min(1, (eyesCursor.y - cy) / 140));
      }
      const ease = 1 - Math.exp(-dt * 14);
      const look = { x: rig.look.x + (lx - rig.look.x) * ease, y: rig.look.y + (ly - rig.look.y) * ease };

      rig = {
        t,
        look,
        open: t < blinkUntil ? 0 : 1,
        mood,
        hover,
        L,
        wing,
        kick,
        swing: th,
        spin: Math.max(-3, Math.min(3, om)),
      };
      center = { x: cx, y: cy };
      sendRect(cx, cy);
    };
    raf = requestAnimationFrame(frame);
    resume = () => {
      if (raf || !alive) return;
      prev = performance.now();
      raf = requestAnimationFrame(frame);
    };

    return () => {
      alive = false;
      resume = undefined;
      cancelAnimationFrame(raf);
      clearTimeout(bt);
      clearTimeout(st);
      clearTimeout(it);
      clearTimeout(bubbleTimer);
      off?.();
      invoke("set_mascot_rect", { rect: null }).catch(() => {});
    };
  });

  // Sapaan singkat saat maskot pertama muncul atau diganti.
  onMount(() => {
    const label = MASCOTS.find((m) => m.id === kind)?.label ?? "";
    const id = setTimeout(() => say(kind === "bat" ? tr("Hoaam...") : tr("Halo, aku {name}!", { name: tr(label).toLowerCase() }), 2200), 700);
    return () => clearTimeout(id);
  });

  const bubbleLeft = $derived(center.x + spec.hw + 6 + 120 > winW);
</script>

<div class="mascot" class:dragging style:left="{ax}px" style:top="{ay}px" style:rotate="{rig.swing}rad">
  <svg class="art" width={80 * K} height={240 * K} style:left="{-40 * K}px" style:top="{-8 * K}px" viewBox="-40 -8 80 240" aria-hidden="true">
    {#if kind === "spider"}
      <Spider r={rig} />
    {:else if kind === "cat"}
      <Cat r={rig} />
    {:else if kind === "bat"}
      <Bat r={rig} />
    {:else if kind === "robot"}
      <Robot r={rig} />
    {:else}
      <Ghost r={rig} />
    {/if}
  </svg>
  <div
    class="hit"
    role="button"
    tabindex="-1"
    aria-label={tr("Maskot poni")}
    title={tr("Klik untuk menyapa, seret untuk menarik, klik kanan untuk ganti tokoh")}
    style:left="{-spec.hw}px"
    style:top="{spec.body + (kind === 'spider' || kind === 'ghost' ? rig.L * K : 0) - spec.hh}px"
    style:width="{spec.hw * 2}px"
    style:height="{spec.hh * 2}px"
    onpointerdown={onDown}
    onpointermove={onMove}
    onpointerup={onUp}
    onpointercancel={onUp}
    oncontextmenu={onContext}
  ></div>
</div>

{#if rig.mood === "sleepy" && !reduce}
  <span class="zzz" style:left="{center.x + 10}px" style:top="{center.y - 22}px" aria-hidden="true"><i>z</i><i>z</i><i>z</i></span>
{/if}

{#if bubble}
  {#key bubble.key}
    <div
      class="bubble"
      class:left={bubbleLeft}
      style:left="{bubbleLeft ? center.x - spec.hw - 6 : center.x + spec.hw + 6}px"
      style:top="{center.y - 12}px"
      transition:scale={{ start: 0.6, duration: 260, easing: backOut }}
    >
      {bubble.text}
    </div>
  {/key}
{/if}

<style>
  .mascot {
    position: absolute;
    width: 0;
    height: 0;
    transform-origin: 0 0;
    pointer-events: none;
  }
  .art {
    position: absolute;
    overflow: visible;
    filter: drop-shadow(0 3px 5px rgba(0, 0, 0, 0.35));
  }
  .hit {
    position: absolute;
    pointer-events: auto;
    cursor: grab;
    border-radius: 14px;
  }
  .dragging .hit {
    cursor: grabbing;
  }
  .bubble {
    position: absolute;
    pointer-events: none;
    white-space: nowrap;
    padding: 4px 9px;
    border-radius: 11px 11px 11px 4px;
    background: #fff;
    color: #1c1c1e;
    font-size: 11.5px;
    font-weight: 650;
    letter-spacing: -0.01em;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.3);
    transform-origin: 0 100%;
  }
  .bubble.left {
    translate: -100% 0;
    border-radius: 11px 11px 4px 11px;
    transform-origin: 100% 100%;
  }
  .zzz {
    position: absolute;
    pointer-events: none;
  }
  .zzz i {
    position: absolute;
    left: 0;
    top: 0;
    font-style: normal;
    font-size: 10px;
    font-weight: 800;
    color: #fff;
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.6);
    opacity: 0;
    animation: z 3s ease-out infinite;
  }
  .zzz i:nth-child(2) {
    animation-delay: 1s;
  }
  .zzz i:nth-child(3) {
    animation-delay: 2s;
  }
  @keyframes z {
    0% {
      opacity: 0;
      transform: translate(0, 4px) scale(0.6);
    }
    25% {
      opacity: 0.95;
    }
    100% {
      opacity: 0;
      transform: translate(12px, -14px) scale(1.2);
    }
  }
</style>
