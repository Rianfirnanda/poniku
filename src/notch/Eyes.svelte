<script lang="ts">
  // Sepasang mata kecil yang hidup: berkedip, melirik ke kursor, dan berubah ekspresi
  // mengikuti apa yang sedang terjadi (musik, fokus, malam hari, notifikasi, Tanya).
  import { untrack } from "svelte";
  import { Phys } from "./spring.svelte";
  import { store, react } from "./state.svelte";
  import { currentMood, nextPoke } from "./mood";
  import { eyesCursor, watchCursor } from "./eyesCursor.svelte";

  // `paused`: mata sedang tidak terlihat (poni menyingkir atau tertutup), jadi tidak perlu hidup.
  let { size = 11, poke = true, paused = false }: { size?: number; poke?: boolean; paused?: boolean } = $props();
  const uid = $props.id();

  // Ukuran dasar tiap gaya mata (lebar dan tinggi relatif terhadap size).
  const DIMS = {
    pill: [0.62, 1],
    round: [0.95, 0.95],
    anime: [0.8, 1.12],
    dot: [0.62, 0.62],
    line: [1.05, 0.34],
  } as const;
  const look = $derived(store.settings.eyeStyle ?? "pill");
  const ew = $derived(Math.round(size * DIMS[look][0]));
  const eh = $derived(Math.max(3, Math.round(size * DIMS[look][1])));
  const gap = $derived(Math.round(size * (look === "round" || look === "anime" ? 0.5 : 0.62)));
  const padX = 5;
  const padY = 4;
  const W = $derived(ew * 2 + gap + padX * 2);
  const H = $derived(Math.max(eh, Math.round(size)) + padY * 2);
  // Tebal lengkung mata senang, dibatasi supaya mata yang lebar tidak menyatu.
  const arcStroke = $derived(Math.min(size * 0.28, Math.max(1.6, Math.max(ew, size * 0.62) * 0.42)));

  const LX = new Phys(0, 260, 24, 0.002);
  const LY = new Phys(0, 260, 24, 0.002);
  const OPEN = new Phys(1, 1400, 55, 0.004);
  const LID = new Phys(1, 120, 16, 0.003);
  const HAP = new Phys(0, 220, 19, 0.003);
  const WINK = new Phys(0, 600, 34, 0.003);
  const HEART = new Phys(0, 220, 17, 0.003);
  const SC = new Phys(1, 320, 13, 0.002);
  // Alis: positif = kesal (sudut dalam turun), negatif = sedih (sudut luar turun).
  const BROW = new Phys(0, 300, 20, 0.003);
  const DIZZY = new Phys(0, 200, 18, 0.003);
  const CONF = new Phys(0, 260, 16, 0.003);

  const mood = $derived(currentMood());

  // Senyum singkat berkala saat musik diputar.
  let squint = $state(false);

  $effect(() => {
    const m = mood;
    SC.target = m === "surprised" ? 1.25 : m === "angry" ? 0.95 : 1;
    LID.target =
      m === "sleepy" ? 0.3 : m === "bored" ? 0.5 : m === "focus" ? 0.6 : m === "sad" ? 0.78 : m === "think" ? 0.85 : 1;
    HAP.target = m === "happy" || (m === "vibe" && squint) ? 1 : 0;
    WINK.target = m === "wink" ? 1 : 0;
    HEART.target = m === "love" ? 1 : 0;
    BROW.target = m === "angry" ? 1 : m === "sad" ? -1 : 0;
    DIZZY.target = m === "dizzy" ? 1 : 0;
    CONF.target = m === "confused" ? 1 : 0;
  });

  let svg: SVGSVGElement | undefined = $state();
  let saccade = $state({ x: 0, y: 0 });

  // Arah pandang: ikuti kursor bila baru bergerak, selain itu melirik ke sana kemari.
  // Hanya bereaksi pada gerakan kursor atau lirikan, bukan pada detak jam.
  const FOLLOW_MS = 3500;
  let rect: DOMRect | undefined;
  let rectAt = 0;
  // Pandangan dibulatkan ke kelipatan 0,1 (pupil bergeser < 0,3 piksel per tingkat): geseran kursor
  // yang tidak terlihat tidak lagi membangunkan pegas dan menggambar ulang mata.
  const steps = (v: number) => Math.round(Math.max(-1, Math.min(1, v)) * 10) / 10;
  // Saat laptop sedang sibuk mata tidak mengikuti kursor, hanya melirik sendiri.
  const follows = $derived(!paused && !store.eco);
  $effect(() => {
    const m = mood;
    let tx = saccade.x;
    let ty = saccade.y;
    let release: ReturnType<typeof setTimeout> | undefined;
    if (m === "think" || m === "confused") {
      tx = m === "confused" ? -0.6 : 0.75;
      ty = -0.85;
    } else if (m === "bored") {
      tx = 0.95;
      ty = 0.1;
    } else if (m === "sad") {
      tx = saccade.x * 0.4;
      ty = 0.6;
    } else if (m === "sleepy") {
      tx = saccade.x * 0.3;
      ty = 0.45;
    } else if (svg && follows && eyesCursor.x >= -5000) {
      const since = Date.now() - eyesCursor.movedAt;
      if (since < FOLLOW_MS) {
        // Ukur letak mata paling sering tiap 0,4 detik; membacanya memaksa tata letak dihitung ulang.
        const t = performance.now();
        if (!rect || t - rectAt > 400) {
          rect = svg.getBoundingClientRect();
          rectAt = t;
        }
        if (rect.width > 0) {
          const dx = eyesCursor.x - (rect.left + rect.width / 2);
          const dy = eyesCursor.y - (rect.top + rect.height / 2);
          tx = steps(dx / 260);
          ty = steps(dy / 150);
        }
        // Setelah kursor diam sebentar, kembali melirik sendiri.
        release = setTimeout(() => (saccade = { ...saccade }), FOLLOW_MS - since + 30);
      }
    }
    if (m === "surprised") ty = Math.min(ty, -0.25);
    if (store.calm) {
      // Gerakan dikurangi: pandangan langsung berpindah, tanpa pegas yang menggambar tiap bingkai.
      LX.snap(tx);
      LY.snap(ty);
    } else {
      LX.target = tx;
      LY.target = ty;
    }
    return () => clearTimeout(release);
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
    react(nextPoke(), 1800);
  }

  // Berkedip, melirik, dan memantau kursor hanya selama mata terlihat.
  $effect(() => {
    if (paused) return;
    // Pembacaan kursor hanya berjalan selama mata memang mengikutinya.
    const stop = follows ? watchCursor() : () => {};
    let alive = true;
    let bt: ReturnType<typeof setTimeout>;
    let st: ReturnType<typeof setTimeout>;
    let qt: ReturnType<typeof setTimeout>;
    const nextBlink = () => {
      const slow = mood === "sleepy";
      bt = setTimeout(
        () => {
          if (!alive) return;
          if (!store.calm) blink(!slow && Math.random() < 0.2);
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
    untrack(() => {
      nextBlink();
      nextSaccade();
      nextSquint();
    });
    return () => {
      alive = false;
      clearTimeout(bt);
      clearTimeout(st);
      clearTimeout(qt);
      stop();
    };
  });

  function spiral(cx: number, cy: number, r: number) {
    let d = "";
    const turns = 2;
    const n = 28;
    for (let i = 0; i <= n; i++) {
      const t = i / n;
      const a = t * turns * Math.PI * 2;
      const rr = r * t;
      d += `${i ? "L" : "M"}${(cx + Math.cos(a) * rr).toFixed(2)} ${(cy + Math.sin(a) * rr).toFixed(2)}`;
    }
    return d;
  }

  function eye(side: -1 | 1) {
    // Bingung: satu mata menyipit, satunya membesar.
    const conf = CONF.x * (side === -1 ? -0.28 : 0.2);
    const s = SC.x * (1 + conf);
    const cx = W / 2 + side * (gap / 2 + ew / 2) + LX.x * ew * (look === "round" ? 0.25 : 0.5);
    const cy = H / 2 + LY.x * eh * 0.2;
    const hap = Math.max(HAP.x, side === -1 ? WINK.x : 0);
    const shut = Math.min(1, Math.max(0, hap));
    const w = ew * s;
    const full = eh * s;
    const h = Math.max(1.4, full * OPEN.x * LID.x * (1 - 0.88 * shut));
    // Kelopak: mata kantuk/fokus/bosan tetap menempel ke garis bawah, bukan mengecil ke tengah.
    const bottom = cy + full / 2;
    const y = LID.x < 0.98 ? bottom - h : cy - h / 2;
    // Lengkung, hati, pusaran, dan alis hanya dihitung saat benar-benar terlihat (hemat kerja tiap bingkai).
    let arc = "";
    if (shut > 0.02) {
      // Sisakan jarak minimal 2px di antara kedua lengkung.
      const arcW = Math.min(Math.max(ew * 0.62, 3.4), (ew + gap - arcStroke) / 2 - 1);
      const arcH = Math.max(eh, size * 0.7);
      arc = `M${cx - arcW} ${cy + arcH * 0.14}Q${cx} ${cy - arcH * 0.5} ${cx + arcW} ${cy + arcH * 0.14}`;
    }
    let heart = "";
    if (HEART.x > 0.02) {
      const k = (Math.max(ew, size * 0.62) * 1.15) / 10;
      heart = `M${cx} ${cy + 4 * k}C${cx - 7 * k} ${cy - 1 * k} ${cx - 4 * k} ${cy - 7 * k} ${cx} ${cy - 3 * k}C${cx + 4 * k} ${cy - 7 * k} ${cx + 7 * k} ${cy - 1 * k} ${cx} ${cy + 4 * k}Z`;
    }
    // Alis berupa potongan segitiga hitam di atas mata.
    const b = BROW.x;
    let brow = "";
    if (Math.abs(b) > 0.01) {
      const inner = side === -1 ? cx + w / 2 + 1.5 : cx - w / 2 - 1.5;
      const outer = side === -1 ? cx - w / 2 - 1.5 : cx + w / 2 + 1.5;
      const top = y - 1.5;
      const deep = Math.abs(b) * h * 0.62;
      brow =
        b > 0
          ? `M${outer} ${top}L${inner} ${top}L${inner} ${top + deep}Z`
          : `M${outer} ${top}L${inner} ${top}L${outer} ${top + deep}Z`;
    }
    // Pupil untuk gaya bulat dan kilau untuk gaya anime.
    const pr = Math.min(w * 0.3, h / 2 - 0.6);
    const px = cx + LX.x * w * 0.2;
    const py = y + h / 2 + LY.x * h * 0.12;
    const gone = Math.max(shut, HEART.x, DIZZY.x);
    return {
      x: cx - w / 2,
      y,
      w,
      h,
      cx,
      cy,
      rx: Math.min(w / 2, h / 2),
      arc,
      heart,
      hap: shut,
      heartA: HEART.x,
      dizzy: DIZZY.x,
      spiral: DIZZY.x > 0.02 ? spiral(cx, cy, Math.max(ew, eh, size * 0.9) * 0.55) : "",
      brow,
      browA: Math.min(1, Math.abs(b) * 1.4) * (1 - gone),
      pr,
      px,
      py,
      show: 1 - gone,
      tilt: BROW.x * 16 * (side === -1 ? 1 : -1),
    };
  }

  const L = $derived(eye(-1));
  const R = $derived(eye(1));
</script>

{#if store.settings.mascot === "eyes"}
  <span class="eyes-box">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <svg
    bind:this={svg}
    class="eyes"
    class:vibe={mood === "vibe" && !store.calm && !paused}
    class:poke
    width={W}
    height={H}
    viewBox="0 0 {W} {H}"
    aria-hidden="true"
    onclick={onPoke}
  >
    {#if look === "anime"}
      <defs>
        <linearGradient id="animeIris" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stop-color="color-mix(in srgb, var(--accent) 55%, #fff)" />
          <stop offset="1" stop-color="var(--accent)" />
        </linearGradient>
      </defs>
    {/if}
    {#each [L, R] as e, i (i)}
      {#if e.show > 0.02}
        {@const cut = e.browA > 0.02 && look !== "line"}
        {#if cut}
          <!-- Alis memotong bentuk mata (bukan menimpanya) supaya bersih di latar apa pun. -->
          <mask id="{uid}-alis-{i}" maskUnits="userSpaceOnUse" x={-W} y={-H} width={W * 3} height={H * 3}>
            <rect x={-W} y={-H} width={W * 3} height={H * 3} fill="#fff" />
            <path d={e.brow} fill="#000" opacity={e.browA} />
          </mask>
        {/if}
        <g opacity={e.show} mask={cut ? `url(#${uid}-alis-${i})` : undefined}>
          {#if look === "round"}
            <rect x={e.x} y={e.y} width={e.w} height={e.h} rx={e.rx} class="pill" />
            {#if e.pr > 0.6}<circle cx={e.px} cy={e.py} r={e.pr} class="pupil" />{/if}
          {:else if look === "anime"}
            <rect x={e.x} y={e.y} width={e.w} height={e.h} rx={e.rx} fill="url(#animeIris)" />
            {#if e.h > eh * 0.55}
              <circle cx={e.x + e.w * 0.32} cy={e.y + e.h * 0.28} r={e.w * 0.2} class="shine" />
              <circle cx={e.x + e.w * 0.68} cy={e.y + e.h * 0.72} r={e.w * 0.1} class="shine" opacity="0.8" />
            {/if}
          {:else if look === "line"}
            <!-- Mata garis memiringkan dirinya sendiri untuk kesal atau sedih. -->
            <rect x={e.x} y={e.y} width={e.w} height={e.h} rx={e.rx} class="pill" transform="rotate({e.tilt} {e.cx} {e.y + e.h / 2})" />
          {:else}
            <rect x={e.x} y={e.y} width={e.w} height={e.h} rx={e.rx} class="pill" />
          {/if}
        </g>
      {/if}
      {#if e.hap > 0.02}
        <path d={e.arc} class="arc" stroke-width={arcStroke} opacity={e.hap * (1 - e.heartA) * (1 - e.dizzy)} />
      {/if}
      {#if e.heartA > 0.02}
        <path d={e.heart} class="heart" opacity={e.heartA} transform-origin="{e.cx} {H / 2}" style:scale={0.6 + 0.4 * e.heartA} />
      {/if}
      {#if e.dizzy > 0.02}
        <path d={e.spiral} class="spiral" opacity={e.dizzy} transform-origin="{e.cx} {e.cy}" style:animation-direction={i ? "reverse" : "normal"} />
      {/if}
    {/each}
  </svg>
  {#if mood === "sleepy" && size >= 10 && !store.calm && !paused}
    <span class="zzz" aria-hidden="true"><i>z</i><i>z</i></span>
  {/if}
  </span>
{/if}

<style>
  .eyes-box {
    position: relative;
    display: inline-flex;
    flex: none;
  }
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
  /* Warna mata mengikuti tinta: putih di poni gelap, gelap di poni terang. */
  .pill {
    fill: rgb(var(--ink));
  }
  .pupil {
    fill: var(--body);
  }
  .shine {
    fill: #fff;
  }
  .spiral {
    fill: none;
    stroke: rgb(var(--ink));
    stroke-width: 1.4;
    stroke-linecap: round;
    animation: spin 0.9s linear infinite;
  }
  @keyframes spin {
    to {
      rotate: 360deg;
    }
  }
  .arc {
    fill: none;
    stroke: rgb(var(--ink));
    stroke-linecap: round;
  }
  .heart {
    fill: #ff5c8a;
  }
  /* Huruf z melayang di atas mata kanan tanpa menggeser isi di sebelahnya. */
  .zzz {
    position: absolute;
    right: 0;
    top: 0;
    width: 0;
    height: 0;
    pointer-events: none;
  }
  .zzz i {
    position: absolute;
    left: -4px;
    top: -3px;
    line-height: 1;
    font-style: normal;
    font-size: 7.5px;
    font-weight: 700;
    color: rgb(var(--ink) / 0.7);
    animation: z 2.6s ease-out infinite;
    opacity: 0;
  }
  .zzz i:nth-child(2) {
    animation-delay: 1.3s;
  }
  @keyframes z {
    0% {
      opacity: 0;
      transform: translate(0, 3px) scale(0.6);
    }
    25% {
      opacity: 0.9;
    }
    100% {
      opacity: 0;
      transform: translate(4px, -3px) scale(1.05);
    }
  }
</style>
