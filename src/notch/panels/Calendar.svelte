<script lang="ts">
  import { tr, locale } from "../../lib/i18n.svelte";
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { openSettings } from "../../lib/api";
  import { dayKey, groupByDay, type CalEvent } from "../../lib/calendar";
  import { store } from "../state.svelte";
  import { calState, loadCalendar } from "./calState.svelte";

  // Nama hari singkat mulai Senin (1 Januari 2024 jatuh pada Senin), mengikuti bahasa.
  const WEEK = $derived(
    Array.from({ length: 7 }, (_, i) =>
      new Intl.DateTimeFormat(locale(), { weekday: "short" }).format(new Date(2024, 0, 1 + i)).replace(".", "").slice(0, 3),
    ),
  );

  const today = $derived(new Date(store.now));
  let view = $state(new Date(new Date().getFullYear(), new Date().getMonth(), 1));
  let selected = $state(new Date());

  const monthLabel = $derived(new Intl.DateTimeFormat(locale(), { month: "long", year: "numeric" }).format(view));
  const cells = $derived.by(() => {
    const first = new Date(view.getFullYear(), view.getMonth(), 1);
    const offset = (first.getDay() + 6) % 7;
    const start = new Date(first);
    start.setDate(1 - offset);
    const days: Date[] = [];
    for (let i = 0; i < 42; i++) {
      const d = new Date(start);
      d.setDate(start.getDate() + i);
      days.push(d);
    }
    // Buang baris terakhir bila seluruhnya bulan berikutnya.
    return days[35].getMonth() !== view.getMonth() ? days.slice(0, 35) : days;
  });

  const byDay = $derived(groupByDay(calState.events));
  const selEvents = $derived(byDay.get(dayKey(selected)) ?? []);
  const sameDay = (a: Date, b: Date) => dayKey(a) === dayKey(b);

  const load = (force = false) => loadCalendar(view, force);

  $effect(() => {
    void view;
    void store.settings.icalUrl;
    load();
  });

  onMount(() => {
    const t = setInterval(() => load(true), 20 * 60_000);
    return () => clearInterval(t);
  });

  function shift(n: number) {
    view = new Date(view.getFullYear(), view.getMonth() + n, 1);
  }
  function goToday() {
    const n = new Date();
    view = new Date(n.getFullYear(), n.getMonth(), 1);
    selected = n;
  }

  const timeFmt = new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit", hour12: false });
  function when(e: CalEvent) {
    if (e.allDay) return tr("Sepanjang hari");
    return `${timeFmt.format(e.start)}–${timeFmt.format(e.end)}`;
  }
</script>

<div class="cal">
  <div class="month">
    <div class="mhead">
      <span class="mtitle">{monthLabel}</span>
      <div class="nav">
        <button class="icon-btn" title={tr("Bulan sebelumnya")} onclick={() => shift(-1)}><ChevronLeft size={15} strokeWidth={2.2} /></button>
        <button class="today-btn" onclick={goToday}>{tr("Hari ini")}</button>
        <button class="icon-btn" title={tr("Bulan berikutnya")} onclick={() => shift(1)}><ChevronRight size={15} strokeWidth={2.2} /></button>
      </div>
    </div>
    <div class="grid">
      {#each WEEK as w (w)}<span class="wd">{w}</span>{/each}
      {#each cells as d (d.getTime())}
        {@const has = byDay.has(dayKey(d))}
        <button
          class="day"
          class:other={d.getMonth() !== view.getMonth()}
          class:today={sameDay(d, today)}
          class:sel={sameDay(d, selected)}
          onclick={() => (selected = d)}
        >
          <span class="num tnum">{d.getDate()}</span>
          {#if has}<span class="dot"></span>{/if}
        </button>
      {/each}
    </div>
  </div>

  <div class="events">
    <div class="ehead">
      <span>{new Intl.DateTimeFormat(locale(), { weekday: "long", day: "numeric", month: "long" }).format(selected)}</span>
      {#if calState.loading}<LoaderCircle size={13} class="spin" />{/if}
    </div>
    {#if !store.settings.icalUrl}
      <div class="connect">
        <span class="cicon"><CalendarDays size={18} strokeWidth={2} /></span>
        <div class="ctitle">{tr("Tampilkan acara Google Calendar")}</div>
        <div class="csub">{tr("Tempel alamat iCal rahasia kalender Anda di Pengaturan.")}</div>
        <button class="btn primary" onclick={() => openSettings("calendar")}>{tr("Hubungkan")}</button>
      </div>
    {:else if calState.error}
      <div class="err">
        <div>{calState.error}</div>
        <button class="link" onclick={() => load(true)}>{tr("Coba lagi")}</button>
      </div>
    {:else if selEvents.length === 0}
      <div class="none" in:fade={{ duration: 150 }}>{tr("Tidak ada acara")}</div>
    {:else}
      <ul class="elist scroll">
        {#each selEvents as e (e.id)}
          <li in:fade={{ duration: 150 }}>
            <span class="bar"></span>
            <div class="einfo">
              <div class="etitle">{e.title}</div>
              <div class="emeta tnum">
                <span class="etime">{when(e)}</span>
                {#if e.location}<span class="loc"><MapPin size={10} strokeWidth={2.4} /><span>{e.location}</span></span>{/if}
              </div>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</div>

<style>
  .cal {
    display: flex;
    gap: 18px;
    padding: 0 16px;
  }
  .month {
    flex: none;
    width: 238px;
  }
  .mhead {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 0 4px 4px;
  }
  .mtitle {
    font-size: 15px;
    font-weight: 680;
    letter-spacing: -0.015em;
    text-transform: capitalize;
  }
  .nav {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .today-btn {
    height: 24px;
    padding: 0 9px;
    border-radius: 6px;
    font-size: 11.5px;
    font-weight: 550;
    color: var(--text-2);
    background: var(--fill-2);
  }
  .today-btn:hover {
    color: var(--text);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    row-gap: 2px;
  }
  .wd {
    text-align: center;
    font-size: 10.5px;
    font-weight: 600;
    color: var(--text-3);
    padding: 2px 0 4px;
  }
  .day {
    position: relative;
    display: grid;
    place-items: center;
    height: 27px;
  }
  .num {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 50%;
    font-size: 12px;
    font-weight: 500;
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.25s var(--spring);
  }
  .day:hover .num {
    background: var(--fill-2);
  }
  .day:active .num {
    transform: scale(0.9);
  }
  .day.other .num {
    color: var(--text-3);
  }
  .day.sel .num {
    background: var(--fill);
    color: var(--text);
  }
  .day.today .num {
    background: linear-gradient(135deg, #ff6482, #ff375f);
    box-shadow: 0 3px 10px -3px rgba(255, 55, 95, 0.8);
    color: #fff;
    font-weight: 650;
  }
  .dot {
    position: absolute;
    bottom: 1px;
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: #ff6482;
  }
  .day.today .dot {
    background: var(--text);
  }

  .events {
    flex: 1;
    min-width: 0;
    border-left: 1px solid rgb(var(--ink) / 0.1);
    padding-left: 16px;
    display: flex;
    flex-direction: column;
  }
  .ehead {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    font-weight: 600;
    padding: 4px 0 10px;
    text-transform: capitalize;
    color: var(--text);
  }
  .none {
    color: var(--text-3);
    font-size: 12.5px;
    padding: 6px 0;
  }
  .elist {
    list-style: none;
    max-height: 190px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: 12px;
    mask-image: linear-gradient(to bottom, #000 calc(100% - 14px), transparent);
  }
  li {
    display: flex;
    gap: 10px;
    padding: 7px 8px;
    border-radius: 9px;
    background: rgb(var(--ink) / 0.06);
  }
  .bar {
    flex: none;
    width: 3px;
    border-radius: 3px;
    background: #ff375f;
  }
  .einfo {
    flex: 1;
    min-width: 0;
  }
  .etitle {
    font-size: 13px;
    font-weight: 550;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .emeta {
    display: flex;
    gap: 8px;
    font-size: 11.5px;
    color: var(--text-2);
  }
  .etime {
    flex: none;
    white-space: nowrap;
  }
  .loc {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    min-width: 0;
  }
  .loc :global(svg) {
    flex: none;
  }
  .loc span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .connect {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 4px 0;
  }
  .cicon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent);
    margin-bottom: 4px;
  }
  .ctitle {
    font-weight: 600;
  }
  .csub {
    font-size: 12px;
    color: var(--text-2);
    margin-bottom: 8px;
  }
  .err {
    font-size: 12.5px;
    color: var(--orange);
    display: flex;
    flex-direction: column;
    gap: 4px;
    align-items: flex-start;
  }
</style>
