import { getWeather, type Weather } from "../lib/weather";
import { store } from "./state.svelte";

class WeatherState {
  data = $state<Weather | null>(null);
  error = $state(false);
  key = "";
  at = 0;
}

export const weatherState = new WeatherState();

/** Ambil cuaca untuk lokasi di Pengaturan; disimpan 15 menit agar tidak berulang. */
export async function loadWeather(force = false) {
  const { lat, lon } = store.settings.place;
  const key = `${lat},${lon}`;
  if (!force && weatherState.key === key && Date.now() - weatherState.at < 15 * 60_000) return;
  weatherState.key = key;
  weatherState.at = Date.now();
  try {
    weatherState.data = await getWeather(lat, lon);
    weatherState.error = false;
  } catch {
    weatherState.error = true;
    weatherState.at = 0;
  }
}
