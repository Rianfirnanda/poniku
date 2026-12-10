<script lang="ts">
  import { tr, locale } from "../../lib/i18n.svelte";
  import { onMount, untrack } from "svelte";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import CalendarClock from "@lucide/svelte/icons/calendar-clock";
  import { dayKey, groupByDay } from "../../lib/calendar";
  import { formatClock, formatCountdown, PRAYER_NAMES } from "../../lib/prayer";
  import { formatTemp } from "../../lib/weather";
  import { store } from "../state.svelte";
  import { prayerInfo } from "../prayerState.svelte";
  import { loadWeather, weatherState } from "../weatherState.svelte";
  import { calState, loadCalendar } from "./calState.svelte";
  import WeatherIcon from "../ui/WeatherIcon.svelte";

  const s = $derived(store.settings);
  const info = $derived(prayerInfo(store.now));
  const weather = $derived(weatherState.data);

  $effect(() => {
    void s.place.lat;
    void s.place.lon;
    untrack(() => loadWeather());
  });
  $effect(() => {
    void s.icalUrl;
    const now = new Date();
    untrack(() => loadCalendar(new Date(now.getFullYear(), now.getMonth(), 1)));
  });
  onMount(() => {
    const t = setInterval(() => loadWeather(), 60_000);
    return () => clearInterval(t);
  });

  // Nama hari singkat mulai Senin (1 Januari 2024 jatuh pada Senin), mengikuti bahasa.
  const WD = $derived(
    Array.from({ length: 7 }, (_, i) =>
      new Intl.DateTimeFormat(locale(), { weekday: "short" }).format(new Date(2024, 0, 1 + i)).replace(".", "").slice(0, 3),
    ),
  );
  const week = $derived.by(() => {
    const today = new Date(store.now);
    const start = new Date(today.getFullYear(), today.getMonth(), today.getDate() - ((today.getDay() + 6) % 7));
    return Array.from({ length: 7 }, (_, i) => new Date(start.getFullYear(), start.getMonth(), start.getDate() + i));
  });
  const todayKey = $derived(dayKey(new Date(store.now)));
  const byDay = $derived(groupByDay(calState.events));
  const monthLabel = $derived(new Intl.DateTimeFormat(locale(), { month: "short" }).format(store.now));

  const nextEvent = $derived(calState.events.filter((e) => e.end > store.now).sort((a, b) => a.start - b.start)[0]);
  const left = $derived(store.todos.filter((t) => !t.done).length);
  const timeFmt = new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit", hour12: false });
  const dayFmt = new Intl.DateTimeFormat(locale(), { weekday: "short", day: "numeric" });

  function eventWhen(start: number, allDay: boolean) {
    const d = new Date(start);
    const k = dayKey(d);
    const prefix = k === todayKey ? "" : dayFmt.format(d) + " · ";
    return prefix + (allDay ? tr("Sepanjang hari") : timeFmt.format(d));
  }
</script>

<div class="widgets">
  <button class="card sky" onclick={() => (store.panel = "prayer")} title={tr("Buka Sholat")}>
    <div class="sky-top">
      <span class="place"><MapPin size={10} strokeWidth={2.6} />{s.place.name}</span>
      {#if weather}<WeatherIcon icon={weather.icon} size={18} />{/if}
    </div>
    <div class="temp tnum">{weather ? formatTemp(weather.temp, s.tempUnit) : "--"}</div>
    <div class="wlabel">{(weather ? tr(weather.label) : null) ?? (weatherState.error ? tr("Cuaca tidak tersedia") : tr("Memuat cuaca"))}</div>
    <div class="pray">
      <div class="pname">{tr(PRAYER_NAMES[info.next.key])} <b class="tnum">{formatClock(info.next.at, s.place.tz)}</b></div>
      <div class="pcount">{formatCountdown(info.next.at - store.now)}</div>
    </div>
  </button>

  <button class="card week" onclick={() => (store.panel = "calendar")} title={tr("Buka Kalender")}>
    <div class="whead">
      <span>{tr("Minggu ini")}</span>
      <span class="mon">{monthLabel}</span>
    </div>
    <div class="days">
      {#each week as d, i (d.getTime())}
        {@const k = dayKey(d)}
        <div class="day" class:today={k === todayKey} class:past={k < todayKey}>
          <span class="wd">{WD[i]}</span>
          <span class="num tnum">{d.getDate()}</span>
          <span class="dot" class:on={byDay.has(k)}></span>
        </div>
      {/each}
    </div>
    <div class="lines">
      {#if nextEvent}
        <div class="line">
          <CalendarClock size={13} strokeWidth={2.2} />
          <span class="ltext">{nextEvent.title}</span>
          <span class="lmeta tnum">{eventWhen(nextEvent.start, nextEvent.allDay)}</span>
        </div>
      {/if}
      <div class="line">
        <CircleCheck size={13} strokeWidth={2.2} />
        <span class="ltext">
          {#if store.todos.length === 0}{tr("Belum ada tugas hari ini")}{:else if left === 0}{tr("Semua tugas selesai")}{:else}{left} {tr("tugas belum selesai")}{/if}
        </span>
      </div>
    </div>
  </button>
</div>

<style>
  .widgets {
    display: grid;
    grid-template-columns: 158px 1fr;
    gap: 10px;
    padding: 0 16px;
  }
  .card {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    text-align: left;
    min-width: 0;
    height: 132px;
    padding: 12px 14px;
    border-radius: 18px;
    color: rgb(var(--ink));
    transition: transform 0.35s var(--spring), filter 0.2s;
  }
  .card:hover {
    filter: brightness(1.12);
  }
  .card:active {
    transform: scale(0.97);
  }

  .sky {
    color: #fff;
    background:
      radial-gradient(120% 90% at 100% 0%, rgba(255, 255, 255, 0.22), transparent 55%),
      linear-gradient(160deg, #3d8bff 0%, #1f5fe0 55%, #1846b5 100%);
    box-shadow: inset 0 0 0 0.5px rgba(255, 255, 255, 0.18);
  }
  .sky-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .place {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .temp {
    margin-top: 2px;
    font-size: 30px;
    font-weight: 300;
    letter-spacing: -0.03em;
    line-height: 1.05;
  }
  .wlabel {
    font-size: 11px;
    font-weight: 550;
    color: rgba(255, 255, 255, 0.82);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pray {
    margin-top: auto;
    padding-top: 7px;
    border-top: 1px solid rgba(255, 255, 255, 0.22);
  }
  .pname {
    font-size: 12px;
    font-weight: 550;
  }
  .pname b {
    font-weight: 700;
  }
  .pcount {
    font-size: 10.5px;
    color: rgba(255, 255, 255, 0.78);
  }

  .week {
    background:
      radial-gradient(100% 80% at 100% 0%, rgba(255, 55, 95, 0.2), transparent 60%),
      rgb(var(--ink) / 0.07);
    box-shadow: inset 0 0 0 0.5px rgb(var(--ink) / 0.08);
  }
  .whead {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    font-weight: 650;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    color: rgb(var(--ink) / 0.5);
  }
  .mon {
    color: var(--red);
  }
  .days {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    margin-top: 6px;
  }
  .day {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
  }
  .wd {
    font-size: 9.5px;
    font-weight: 600;
    color: rgb(var(--ink) / 0.42);
  }
  .num {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 50%;
    font-size: 12.5px;
    font-weight: 600;
  }
  .day.past .num {
    color: rgb(var(--ink) / 0.4);
  }
  .day.today .num {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .day.today .wd {
    color: rgb(var(--ink));
  }
  .dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
  }
  .dot.on {
    background: rgb(var(--ink) / 0.55);
  }
  .lines {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    font-size: 11.5px;
    color: rgb(var(--ink) / 0.85);
  }
  .line :global(svg) {
    flex: none;
    color: rgb(var(--ink) / 0.5);
  }
  .ltext {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .lmeta {
    flex: none;
    font-size: 10.5px;
    color: rgb(var(--ink) / 0.5);
  }
</style>
