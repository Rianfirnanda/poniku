<script lang="ts">
  // Pratinjau kecil maskot di Pengaturan: berkedip, berayun pelan, dan senang saat disentuh.
  import { onMount } from "svelte";
  import type { Mascot } from "../lib/settings";
  import type { Rig } from "../notch/mascots/rig";
  import Spider from "../notch/mascots/Spider.svelte";
  import Cat from "../notch/mascots/Cat.svelte";
  import Bat from "../notch/mascots/Bat.svelte";
  import Robot from "../notch/mascots/Robot.svelte";
  import Ghost from "../notch/mascots/Ghost.svelte";

  let { kind, active = false }: { kind: Mascot; active?: boolean } = $props();

  let hover = $state(false);
  let rig = $state<Rig>({ t: 0, look: { x: 0, y: 0 }, open: 1, mood: "idle", hover: false, L: 14, wing: 0, kick: 0, swing: 0, spin: 0 });
  let box: HTMLDivElement | undefined = $state();
  let mouse = { x: 0, y: 0, at: 0 };

  onMount(() => {
    let raf = 0;
    let t = Math.random() * 10;
    let prev = performance.now();
    let blinkAt = t + 2 + Math.random() * 3;
    let wing = 0;
    const frame = (now: number) => {
      raf = requestAnimationFrame(frame);
      const dt = Math.min(0.05, (now - prev) / 1000);
      prev = now;
      t += dt;
      if (t > blinkAt + 0.14) blinkAt = t + 2 + Math.random() * 3.5;
      wing += ((hover ? 1 : kind === "bat" ? 0 : 0) - wing) * Math.min(1, dt * 8);
      let look = { x: Math.sin(t * 0.7) * 0.5, y: 0.2 };
      if (box && performance.now() - mouse.at < 2000) {
        const r = box.getBoundingClientRect();
        look = {
          x: Math.max(-1, Math.min(1, (mouse.x - (r.left + r.width / 2)) / 120)),
          y: Math.max(-1, Math.min(1, (mouse.y - (r.top + r.height * 0.6)) / 80)),
        };
      }
      const swing = Math.sin(t * 2.2) * (hover ? 0.16 : 0.06);
      rig = {
        t,
        look,
        open: t > blinkAt && t < blinkAt + 0.14 ? 0 : 1,
        mood: hover ? "happy" : kind === "bat" ? "sleepy" : "idle",
        hover,
        L: kind === "spider" ? 14 + Math.sin(t * 1.3) * 3 : kind === "ghost" ? (hover ? 6 : 0) : 0,
        wing,
        kick: hover ? 0.6 : 0,
        swing,
        spin: Math.cos(t * 2.2) * 0.3,
      };
    };
    raf = requestAnimationFrame(frame);
    const onMove = (e: PointerEvent) => (mouse = { x: e.clientX, y: e.clientY, at: performance.now() });
    window.addEventListener("pointermove", onMove);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("pointermove", onMove);
    };
  });
</script>

<div
  class="pv"
  class:active
  bind:this={box}
  role="presentation"
  onpointerenter={() => (hover = true)}
  onpointerleave={() => (hover = false)}
>
  <div class="bar">
    {#if kind === "eyes"}
      <svg width="26" height="14" viewBox="0 0 26 14" aria-hidden="true">
        <rect x="5" y="2" width="6" height={rig.open ? 10 : 1.6} rx="3" fill="#fff" transform="translate({rig.look.x * 2} {rig.open ? 0 : 4.2})" />
        <rect x="15" y="2" width="6" height={rig.open ? 10 : 1.6} rx="3" fill="#fff" transform="translate({rig.look.x * 2} {rig.open ? 0 : 4.2})" />
      </svg>
    {/if}
  </div>
  {#if kind !== "eyes" && kind !== "none"}
    <svg class="art" width="80" height="80" viewBox="-40 -4 80 80" aria-hidden="true">
      <g transform="rotate({(rig.swing * 180) / Math.PI})">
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
      </g>
    </svg>
  {/if}
</div>

<style>
  .pv {
    position: relative;
    height: 92px;
    border-radius: 12px;
    overflow: hidden;
    background:
      radial-gradient(120% 80% at 50% 0%, rgba(255, 255, 255, 0.1), transparent 70%),
      linear-gradient(160deg, #3a4a6b, #23283a);
  }
  .bar {
    position: absolute;
    top: 0;
    left: 50%;
    z-index: 1;
    translate: -50% 0;
    width: 76px;
    height: 20px;
    border-radius: 0 0 10px 10px;
    background: #000;
    display: grid;
    place-items: center;
  }
  .art {
    position: absolute;
    left: 50%;
    top: 19px;
    margin-left: -40px;
    margin-top: -4px;
    overflow: visible;
    filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.35));
  }
</style>
