<script module lang="ts">
  const N = 40;
  // Riwayat kecepatan disimpan di luar komponen supaya grafik tidak mulai dari kosong setiap halaman dibuka.
  const past = { down: Array<number>(N).fill(0), up: Array<number>(N).fill(0) };
</script>

<script lang="ts">
  import { tr, locale } from "../../lib/i18n.svelte";
  import ArrowDown from "@lucide/svelte/icons/arrow-down";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import Power from "@lucide/svelte/icons/power";
  import { invoke } from "../../lib/api";
  import { store } from "../state.svelte";
  import { net, NET_HISTORY } from "../net.svelte";
  import { SLOW_MS } from "../../lib/netlogic";

  interface Stats {
    cpu: number;
    memUsed: number;
    memTotal: number;
    diskUsed: number;
    diskTotal: number;
    netDown: number;
    netUp: number;
    uptimeS: number;
    /** Proses terberat menurut prosesor, persen dari seluruh kapasitas. */
    top?: { name: string; cpu: number }[];
  }

  let s = $state<Stats | null>(null);
  let down = $state<number[]>(past.down);
  let up = $state<number[]>(past.up);

  $effect(() => {
    if (!store.open) return;
    let alive = true;
    const read = async () => {
      const v = await invoke<Stats>("sys_stats").catch(() => null);
      if (!alive || !v) return;
      s = v;
      down = past.down = [...past.down, v.netDown].slice(-N);
      up = past.up = [...past.up, v.netUp].slice(-N);
    };
    read();
    const t = setInterval(read, 1200);
    return () => {
      alive = false;
      clearInterval(t);
    };
  });

  const gb = (b: number) => (b / 1024 ** 3).toLocaleString(locale(), { maximumFractionDigits: b >= 100 * 1024 ** 3 ? 0 : 1 });
  function speed(bps: number) {
    const bits = bps * 8;
    if (bits >= 1e6) return `${(bits / 1e6).toLocaleString(locale(), { maximumFractionDigits: 1 })} Mbps`;
    if (bits >= 1e3) return `${Math.round(bits / 1e3)} kbps`;
    return `${Math.round(bits)} bps`;
  }
  function uptime(sec: number) {
    const d = Math.floor(sec / 86400);
    const h = Math.floor((sec % 86400) / 3600);
    const m = Math.floor((sec % 3600) / 60);
    return d ? tr("{d} hari {h} jam", { d, h }) : h ? tr("{h} jam {m} menit", { h, m }) : tr("{m} menit", { m });
  }

  const gauges = $derived(
    s
      ? [
          { key: "cpu", label: "CPU", pct: s.cpu, detail: "prosesor", a: "#40c8e0", b: "#0a84ff" },
          {
            key: "mem",
            label: "Memori",
            pct: s.memTotal ? (s.memUsed / s.memTotal) * 100 : 0,
            detail: `${gb(s.memUsed)} / ${gb(s.memTotal)} GB`,
            a: "#bf5af2",
            b: "#ff375f",
          },
          {
            key: "disk",
            label: "Disk C:",
            pct: s.diskTotal ? (s.diskUsed / s.diskTotal) * 100 : 0,
            detail: tr("{n} GB bebas", { n: gb(s.diskTotal - s.diskUsed) }),
            a: "#30d158",
            b: "#40c8e0",
          },
        ]
      : [],
  );

  // Batang tiap proses dibandingkan dengan yang terberat, bukan dengan 100%, supaya selisihnya terlihat.
  const topMax = $derived(Math.max(1, ...(s?.top ?? []).map((p) => p.cpu)));
  const pct = (v: number) => `${v >= 10 ? Math.round(v) : v.toFixed(1)}%`;

  function spark(vals: number[], w: number, h: number) {
    // Skala minimal 20 kB/s agar lalu lintas kecil tidak terlihat seperti lonjakan.
    const max = Math.max(20_000, ...down, ...up);
    const step = w / (N - 1);
    return vals.map((v, i) => `${i ? "L" : "M"}${(i * step).toFixed(1)} ${(h - 2 - (v / max) * (h - 6)).toFixed(1)}`).join("");
  }

  const R = 27;
  const C = 2 * Math.PI * R;
</script>

<div class="sys">
  <div class="gauges">
    {#each gauges as g (g.key)}
      <div class="g" style:--a={g.a} style:--b={g.b}>
        <div class="ring">
          <svg width="66" height="66" viewBox="0 0 66 66" aria-hidden="true">
            <defs>
              <linearGradient id="gg-{g.key}" x1="0" y1="0" x2="1" y2="1">
                <stop offset="0" stop-color={g.a} />
                <stop offset="1" stop-color={g.b} />
              </linearGradient>
            </defs>
            <circle cx="33" cy="33" r={R} class="track" />
            <circle
              cx="33"
              cy="33"
              r={R}
              class="prog"
              stroke="url(#gg-{g.key})"
              stroke-dasharray={C}
              stroke-dashoffset={C * (1 - Math.min(100, g.pct) / 100)}
            />
          </svg>
          <span class="pct tnum"><span>{Math.round(g.pct)}<small>%</small></span></span>
        </div>
        <span class="glabel">{tr(g.label)}</span>
        <span class="gdetail tnum">{tr(g.detail)}</span>
      </div>
    {:else}
      <div class="loading">{tr("Membaca kondisi laptop...")}</div>
    {/each}
  </div>

  {#if s}
    <div class="net">
      <div class="rates">
        <span class="rate d"><ArrowDown size={12} strokeWidth={2.6} /><b class="tnum">{speed(s.netDown)}</b></span>
        <span class="rate u"><ArrowUp size={12} strokeWidth={2.6} /><b class="tnum">{speed(s.netUp)}</b></span>
        <span class="up"><Power size={11} strokeWidth={2.4} />{tr("Menyala")} {uptime(s.uptimeS)}</span>
      </div>
      <svg class="chart" viewBox="0 0 400 40" preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <linearGradient id="nd" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#40c8e0" stop-opacity="0.45" />
            <stop offset="1" stop-color="#40c8e0" stop-opacity="0" />
          </linearGradient>
        </defs>
        <path d="{spark(down, 400, 40)}L400 40L0 40Z" fill="url(#nd)" />
        <path d={spark(down, 400, 40)} class="ln d" />
        <path d={spark(up, 400, 40)} class="ln u" />
      </svg>
    </div>
  {/if}

  {#if s?.top?.length}
    <div class="top">
      <span class="toph">{tr("Proses terberat")}</span>
      {#each s.top as p (p.name)}
        <div class="proc">
          <span class="pname" title={p.name}>{p.name}</span>
          <span class="pbar" aria-hidden="true"><i style:transform="scaleX({Math.max(0.03, p.cpu / topMax)})"></i></span>
          <b class="tnum">{pct(p.cpu)}</b>
        </div>
      {/each}
    </div>
  {/if}

  {#if net.known}
    <div class="ping" class:off={net.offline}>
      <span class="dot"></span>
      <b>{net.offline ? tr("Internet terputus") : tr("Internet tersambung")}</b>
      {#if net.ms !== null && !net.offline}<span class="ms tnum">{net.ms} ms</span>{/if}
      <span class="ticks" aria-hidden="true">
        {#each { length: NET_HISTORY } as _, i (i)}
          {@const v = net.history[i - (NET_HISTORY - net.history.length)]}
          <i
            class:bad={v === null}
            class:slow={typeof v === "number" && v > SLOW_MS}
            style:height="{v === undefined ? 2 : v === null ? 14 : Math.max(3, Math.min(14, (v / SLOW_MS) * 14))}px"
          ></i>
        {/each}
      </span>
    </div>
  {/if}
</div>

<style>
  .sys {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 16px 2px;
  }
  .gauges {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  .g {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 8px 4px 7px;
    border-radius: 16px;
    background: linear-gradient(160deg, color-mix(in srgb, var(--a) 16%, transparent), rgb(var(--ink) / 0.03));
    box-shadow: inset 0 0 0 0.5px color-mix(in srgb, var(--a) 30%, transparent);
  }
  .ring {
    position: relative;
    width: 66px;
    height: 66px;
  }
  .ring svg {
    transform: rotate(-90deg);
    overflow: visible;
  }
  .track {
    fill: none;
    stroke: rgb(var(--ink) / 0.08);
    stroke-width: 7;
  }
  .prog {
    fill: none;
    stroke-width: 7;
    stroke-linecap: round;
    transition: stroke-dashoffset 0.9s var(--spring);
    filter: drop-shadow(0 0 4px color-mix(in srgb, var(--a) 60%, transparent));
  }
  .pct {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 16px;
    font-weight: 750;
    color: rgb(var(--ink));
  }
  .pct small {
    font-size: 10px;
    font-weight: 600;
    color: rgb(var(--ink) / 0.55);
  }
  .glabel {
    margin-top: 3px;
    font-size: 12px;
    font-weight: 650;
    color: rgb(var(--ink));
  }
  .gdetail {
    font-size: 10.5px;
    color: rgb(var(--ink) / 0.5);
  }
  .loading {
    grid-column: 1 / -1;
    padding: 30px 0;
    text-align: center;
    font-size: 12px;
    color: rgb(var(--ink) / 0.45);
  }
  .top {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 8px 12px 9px;
    border-radius: 14px;
    background: rgb(var(--ink) / 0.05);
    font-size: 12px;
  }
  .toph {
    font-size: 11px;
    font-weight: 650;
    color: rgb(var(--ink) / 0.5);
  }
  .proc {
    display: grid;
    grid-template-columns: minmax(0, 118px) 1fr 42px;
    align-items: center;
    gap: 8px;
  }
  .pname {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: rgb(var(--ink));
  }
  .pbar {
    height: 5px;
    border-radius: 2.5px;
    background: rgb(var(--ink) / 0.08);
    overflow: hidden;
  }
  .pbar i {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 2.5px;
    background: linear-gradient(90deg, #40c8e0, #0a84ff);
    /* Panjang batang diubah lewat transform, yang dikerjakan kartu grafis. */
    transform-origin: 0 50%;
    transition: transform 0.5s var(--spring);
  }
  .proc b {
    text-align: right;
    font-weight: 650;
    color: rgb(var(--ink));
  }
  .ping {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 12px;
    border-radius: 11px;
    background: rgb(var(--ink) / 0.05);
    font-size: 12px;
  }
  .ping b {
    font-weight: 650;
    color: rgb(var(--ink));
  }
  .ping .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--green);
  }
  .ping.off .dot {
    background: var(--red);
  }
  .ms {
    color: rgb(var(--ink) / 0.5);
  }
  .ticks {
    margin-left: auto;
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 14px;
  }
  .ticks i {
    width: 3px;
    border-radius: 1.5px;
    background: color-mix(in srgb, var(--green) 75%, transparent);
  }
  .ticks i.slow {
    background: var(--orange);
  }
  .ticks i.bad {
    background: var(--red);
  }
  .net {
    position: relative;
    padding: 7px 12px 0;
    border-radius: 14px;
    background: rgb(var(--ink) / 0.05);
    overflow: hidden;
  }
  .rates {
    display: flex;
    align-items: center;
    gap: 14px;
    font-size: 12px;
  }
  .rate {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .rate b {
    font-weight: 650;
    color: rgb(var(--ink));
  }
  .rate.d {
    color: #40c8e0;
  }
  .rate.u {
    color: #ff6b9a;
  }
  .up {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    color: rgb(var(--ink) / 0.45);
  }
  .chart {
    display: block;
    width: calc(100% + 24px);
    height: 34px;
    margin: 2px -12px 0;
  }
  .ln {
    fill: none;
    stroke-width: 1.6;
    vector-effect: non-scaling-stroke;
    stroke-linejoin: round;
  }
  .ln.d {
    stroke: #40c8e0;
  }
  .ln.u {
    stroke: #ff6b9a;
    stroke-opacity: 0.85;
  }
</style>
