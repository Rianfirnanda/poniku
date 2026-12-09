import { fetchJson } from "./api";
import type { Place } from "./settings";

interface GeoResult {
  results?: {
    name: string;
    latitude: number;
    longitude: number;
    timezone: string;
    country?: string;
    admin1?: string;
    admin2?: string;
  }[];
}

export async function searchPlaces(q: string): Promise<Place[]> {
  const query = q.trim();
  if (query.length < 2) return [];
  const url = `https://geocoding-api.open-meteo.com/v1/search?name=${encodeURIComponent(query)}&count=8&language=id&format=json`;
  const r = await fetchJson<GeoResult>(url);
  return (r.results ?? []).map((x) => ({
    name: x.name,
    region: [x.admin2 && x.admin2 !== x.name ? x.admin2 : null, x.admin1, x.country].filter(Boolean).join(", "),
    lat: x.latitude,
    lon: x.longitude,
    tz: x.timezone || Intl.DateTimeFormat().resolvedOptions().timeZone,
  }));
}
