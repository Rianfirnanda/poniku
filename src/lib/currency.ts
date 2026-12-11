import { locale, tr } from "./i18n.svelte";
import { fetchJson } from "./api";
import type { CurrencyQuery } from "./calc";

interface Cache {
  at: number;
  base: string;
  rates: Record<string, number>;
}

const KEY = "cilukba.rates";
const TTL = 6 * 3600_000;

function readCache(): Cache | null {
  try {
    const c = JSON.parse(localStorage.getItem(KEY) ?? "null") as Cache | null;
    return c && Date.now() - c.at < TTL ? c : null;
  } catch {
    return null;
  }
}

async function loadRates(): Promise<Cache> {
  const cached = readCache();
  if (cached) return cached;
  let c: Cache;
  try {
    const r = await fetchJson<{ result: string; rates: Record<string, number> }>("https://open.er-api.com/v6/latest/USD");
    if (r.result !== "success") throw new Error("rates");
    c = { at: Date.now(), base: "USD", rates: r.rates };
  } catch {
    const r = await fetchJson<{ rates: Record<string, number> }>("https://api.frankfurter.app/latest?from=USD");
    c = { at: Date.now(), base: "USD", rates: { ...r.rates, USD: 1 } };
  }
  localStorage.setItem(KEY, JSON.stringify(c));
  return c;
}

export async function convert(q: CurrencyQuery): Promise<number> {
  const c = await loadRates();
  const a = c.rates[q.from];
  const b = c.rates[q.to];
  if (!a) throw new Error(tr("Mata uang {c} tidak dikenal", { c: q.from }));
  if (!b) throw new Error(tr("Mata uang {c} tidak dikenal", { c: q.to }));
  return (q.amount / a) * b;
}

export function formatMoney(n: number, cur: string) {
  try {
    return new Intl.NumberFormat(locale(), {
      style: "currency",
      currency: cur,
      maximumFractionDigits: Math.abs(n) >= 100 ? 0 : 2,
    }).format(n);
  } catch {
    return `${n.toFixed(2)} ${cur}`;
  }
}
