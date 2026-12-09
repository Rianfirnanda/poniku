import { fetchJson } from "./api";

export type WeatherIcon =
  | "sun"
  | "moon"
  | "cloud-sun"
  | "cloud-moon"
  | "cloud"
  | "fog"
  | "drizzle"
  | "rain"
  | "storm"
  | "snow"
  | "sleet";

export interface HourForecast {
  at: number;
  temp: number;
  icon: WeatherIcon;
}

export interface Weather {
  at: number;
  temp: number;
  label: string;
  icon: WeatherIcon;
  hours: HourForecast[];
  rainMm: number;
}

/** Terjemahkan kode simbol MET Norway menjadi label dan ikon. */
export function describe(symbol: string): { label: string; icon: WeatherIcon } {
  const night = symbol.endsWith("_night") || symbol.endsWith("_polartwilight");
  const s = symbol.replace(/_(day|night|polartwilight)$/, "");
  if (s.includes("thunder")) return { label: "Badai petir", icon: "storm" };
  if (s.includes("sleet")) return { label: "Hujan es", icon: "sleet" };
  if (s.includes("snow")) return { label: "Salju", icon: "snow" };
  if (s.startsWith("heavyrain")) return { label: "Hujan lebat", icon: "rain" };
  if (s.startsWith("lightrain")) return { label: "Gerimis", icon: "drizzle" };
  if (s.startsWith("rain")) return { label: "Hujan", icon: "rain" };
  if (s === "fog") return { label: "Berkabut", icon: "fog" };
  if (s === "cloudy") return { label: "Berawan", icon: "cloud" };
  if (s === "partlycloudy") return { label: "Berawan sebagian", icon: night ? "cloud-moon" : "cloud-sun" };
  if (s === "fair") return { label: "Cerah berawan", icon: night ? "cloud-moon" : "cloud-sun" };
  if (s === "clearsky") return { label: "Cerah", icon: night ? "moon" : "sun" };
  return { label: "Berawan", icon: "cloud" };
}

interface MetResponse {
  properties: {
    timeseries: {
      time: string;
      data: {
        instant: { details: { air_temperature: number } };
        next_1_hours?: { summary: { symbol_code: string }; details?: { precipitation_amount?: number } };
        next_6_hours?: { summary: { symbol_code: string } };
      };
    }[];
  };
}

const cache = new Map<string, Weather>();

export async function getWeather(lat: number, lon: number): Promise<Weather> {
  const key = `${lat.toFixed(3)},${lon.toFixed(3)}`;
  const c = cache.get(key);
  if (c && Date.now() - c.at < 30 * 60_000) return c;
  const url = `https://api.met.no/weatherapi/locationforecast/2.0/compact?lat=${lat.toFixed(4)}&lon=${lon.toFixed(4)}`;
  const r = await fetchJson<MetResponse>(url);
  const series = r.properties.timeseries;
  const now = Date.now();
  const idx = Math.max(
    0,
    series.findIndex((s) => Date.parse(s.time) + 3600_000 > now),
  );
  const cur = series[idx];
  const sym = cur.data.next_1_hours?.summary.symbol_code ?? cur.data.next_6_hours?.summary.symbol_code ?? "cloudy";
  const d = describe(sym);
  const hours: HourForecast[] = [];
  for (let i = idx + 1; i < series.length && hours.length < 5; i++) {
    const s = series[i];
    const t = Date.parse(s.time);
    const code = s.data.next_1_hours?.summary.symbol_code ?? s.data.next_6_hours?.summary.symbol_code;
    if (!code) continue;
    hours.push({ at: t, temp: s.data.instant.details.air_temperature, icon: describe(code).icon });
  }
  const w: Weather = {
    at: Date.now(),
    temp: cur.data.instant.details.air_temperature,
    label: d.label,
    icon: d.icon,
    hours,
    rainMm: cur.data.next_1_hours?.details?.precipitation_amount ?? 0,
  };
  cache.set(key, w);
  return w;
}

export function formatTemp(c: number, unit: "c" | "f") {
  const v = unit === "f" ? (c * 9) / 5 + 32 : c;
  return `${Math.round(v)}°`;
}
