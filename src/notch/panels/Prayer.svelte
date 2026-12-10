<script lang="ts">
  import { tr, locale } from "../../lib/i18n.svelte";
  import { onMount } from "svelte";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import { openSettings } from "../../lib/api";
  import { formatClock, formatCountdown, METHODS, OBLIGATORY, PRAYER_NAMES, type PrayerKey } from "../../lib/prayer";
  import { formatTemp } from "../../lib/weather";
  import { loadWeather, weatherState } from "../weatherState.svelte";
  import { store } from "../state.svelte";
  import { prayerInfo } from "../prayerState.svelte";
  import WeatherIcon from "../ui/WeatherIcon.svelte";

  const s = $derived(store.settings);
  const info = $derived(prayerInfo(store.now));
  const tz = $derived(s.place.tz);
  const order: PrayerKey[] = ["imsak", "fajr", "sunrise", "dhuhr", "asr", "maghrib", "isha"];

  // Kemajuan dari waktu sholat sebelumnya menuju berikutnya.
  const progress = $derived.by(() => {
    const { today, next } = info;
    let prev = NaN;
    for (const k of OBLIGATORY) if (today[k] <= store.now) prev = today[k];
    if (!Number.isFinite(prev)) prev = today.isha - 86_400_000;
    const span = next.at - prev;
    return span > 0 ? Math.min(1, Math.max(0, (store.now - prev) / span)) : 0;
  });

  const weather = $derived(weatherState.data);
  const wError = $derived(weatherState.error);

  $effect(() => {
    void s.place.lat;
    void s.place.lon;
    loadWeather();
  });

  onMount(() => {
    const t = setInterval(() => loadWeather(), 60_000);
    return () => clearInterval(t);
  });

  const hourFmt = $derived(new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit", hour12: false, timeZone: tz }));
</script>

<div class="prayer">
  <div class="top">
    <button class="place" title={tr("Ubah lokasi")} onclick={() => openSettings("prayer")}>
      <MapPin size={12} strokeWidth={2.4} />
      {s.place.name}
    </button>
    {#if weather}
      <div class="now-weather">
        <WeatherIcon icon={weather.icon} size={16} />
        <span class="temp tnum">{formatTemp(weather.temp, s.tempUnit)}</span>
        <span class="wlabel">{tr(weather.label)}</span>
      </div>
    {:else if wError}
      <button class="link small" onclick={() => loadWeather(true)}>{tr("Cuaca gagal dimuat, coba lagi")}</button>
    {/if}
  </div>

  <div class="hero">
    <div>
      <div class="label">{tr("Berikutnya")}</div>
      <div class="next-name">{tr(PRAYER_NAMES[info.next.key])}</div>
    </div>
    <div class="hero-right">
      <div class="next-time tnum">{formatClock(info.next.at, tz)}</div>
      <div class="countdown">{formatCountdown(info.next.at - store.now)}</div>
    </div>
  </div>
  <div class="track"><div class="fill" style:width="{progress * 100}%"></div></div>

  <div class="times">
    {#each order as k (k)}
      <div class="slot" class:current={info.next.current === k} class:next={info.next.key === k} class:minor={k === "imsak" || k === "sunrise"}>
        <span class="sname">{tr(PRAYER_NAMES[k])}</span>
        <span class="stime tnum">{formatClock(info.today[k], tz)}</span>
      </div>
    {/each}
  </div>

  {#if weather && weather.hours.length}
    <div class="hours">
      {#each weather.hours as h (h.at)}
        <div class="hour">
          <span class="htime tnum">{hourFmt.format(h.at)}</span>
          <WeatherIcon icon={h.icon} size={15} />
          <span class="htemp tnum">{formatTemp(h.temp, s.tempUnit)}</span>
        </div>
      {/each}
    </div>
  {/if}

  <div class="foot">
    <span>{METHODS[s.prayerMethod]?.label ?? "Kemenag RI"}</span>
    <span>{tr("Cuaca: MET Norway")}</span>
  </div>
</div>

<style>
  .prayer {
    padding: 0 20px;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 4px;
  }
  .place {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 9px 0 7px;
    border-radius: 12px;
    background: var(--fill-2);
    font-size: 12px;
    font-weight: 550;
    color: var(--text-2);
    transition: color 0.15s;
  }
  .place:hover {
    color: var(--text);
  }
  .now-weather {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-2);
    font-size: 12.5px;
  }
  .temp {
    color: var(--text);
    font-weight: 650;
    font-size: 14px;
  }
  .small {
    font-size: 12px;
  }

  .hero {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    margin-top: 8px;
    padding: 12px 14px 10px;
    border-radius: 16px 16px 0 0;
    background:
      radial-gradient(90% 120% at 100% 0%, rgba(48, 209, 88, 0.3), transparent 60%),
      linear-gradient(160deg, rgba(48, 209, 88, 0.18), rgba(64, 200, 224, 0.06));
  }
  .next-name {
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.03em;
    line-height: 1.1;
    margin-top: 2px;
  }
  .hero-right {
    text-align: right;
  }
  .next-time {
    font-size: 26px;
    font-weight: 300;
    letter-spacing: -0.02em;
    line-height: 1.1;
  }
  .countdown {
    font-size: 12px;
    font-weight: 600;
    color: #30d158;
    margin-top: 2px;
  }
  .track {
    height: 4px;
    border-radius: 0 0 4px 4px;
    background: rgba(48, 209, 88, 0.15);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, #30d158, #40c8e0);
    transition: width 1s linear;
  }

  .times {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 4px;
    margin-top: 10px;
  }
  .slot {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 8px 0 7px;
    border-radius: 10px;
    background: var(--fill-3);
    border: 0.5px solid transparent;
    transition: background 0.3s;
  }
  .slot.minor {
    background: transparent;
  }
  .sname {
    font-size: 11px;
    color: var(--text-2);
  }
  .stime {
    font-size: 13.5px;
    font-weight: 600;
  }
  .slot.minor .stime {
    font-weight: 500;
    color: var(--text-2);
  }
  .slot.current {
    background: color-mix(in srgb, #30d158 20%, transparent);
  }
  .slot.current .sname {
    color: var(--text);
  }
  .slot.next {
    border-color: color-mix(in srgb, #30d158 55%, transparent);
  }

  .hours {
    display: flex;
    justify-content: space-between;
    margin-top: 12px;
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--fill-3);
  }
  .hour {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    color: var(--text-2);
  }
  .htime {
    font-size: 11px;
  }
  .htemp {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
  }
  .foot {
    display: flex;
    justify-content: space-between;
    margin-top: 10px;
    padding: 0 4px;
    font-size: 10.5px;
    color: var(--text-3);
  }
</style>
