import { fetchText } from "./api";

export interface LyricLine {
  t: number;
  text: string;
}

export interface Lyrics {
  synced: LyricLine[];
  plain: string[];
  instrumental: boolean;
}

/** Ubah teks LRC menjadi baris berwaktu (ms), terurut. */
export function parseLrc(lrc: string): LyricLine[] {
  const out: LyricLine[] = [];
  let offset = 0;
  for (const raw of lrc.split(/\r?\n/)) {
    const off = /^\[offset:\s*([+-]?\d+)\s*\]/i.exec(raw);
    if (off) {
      offset = Number(off[1]);
      continue;
    }
    const stamps = [...raw.matchAll(/\[(\d{1,3}):(\d{1,2})(?:[.:](\d{1,3}))?\]/g)];
    if (!stamps.length) continue;
    const text = raw.replace(/\[[^\]]*\]/g, "").trim();
    for (const s of stamps) {
      const frac = s[3] ? Number(s[3].padEnd(3, "0").slice(0, 3)) : 0;
      const t = Number(s[1]) * 60_000 + Number(s[2]) * 1000 + frac - offset;
      out.push({ t: Math.max(0, t), text });
    }
  }
  return out.sort((a, b) => a.t - b.t);
}

/** Indeks baris aktif untuk posisi tertentu (-1 jika belum mulai). */
export function activeLine(lines: LyricLine[], posMs: number): number {
  let lo = 0;
  let hi = lines.length - 1;
  let ans = -1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (lines[mid].t <= posMs) {
      ans = mid;
      lo = mid + 1;
    } else hi = mid - 1;
  }
  return ans;
}

const NOISE =
  /\s*[([](?:official|offisial|lyric|lirik|audio|video|music video|mv|m\/v|visualizer|hd|hq|4k|live|remaster(?:ed)?|explicit|clean|full album|cover|karaoke)[^)\]]*[)\]]/gi;

/** Bersihkan judul dari YouTube dan sejenisnya; pisahkan "Artis - Judul" bila perlu. */
export function cleanTrack(title: string, artist: string): { title: string; artist: string } {
  let t = title.replace(NOISE, "").replace(/\s*\|.*$/, "").replace(/\s{2,}/g, " ").trim();
  let a = artist.replace(/\s*-\s*Topic$/i, "").replace(/VEVO$/i, "").trim();
  const dash = /^(.+?)\s+[-–—]\s+(.+)$/.exec(t);
  if (dash) {
    const [, left, right] = dash;
    if (!a || left.toLowerCase().includes(a.toLowerCase()) || a.toLowerCase().includes(left.toLowerCase())) {
      a = left.trim();
      t = right.trim();
    }
  }
  t = t.replace(/\s*[([](?:feat\.?|ft\.?)[^)\]]*[)\]]/gi, "").trim();
  return { title: t || title, artist: a };
}

interface LrcLibItem {
  trackName: string;
  artistName: string;
  duration: number;
  instrumental: boolean;
  plainLyrics: string | null;
  syncedLyrics: string | null;
}

const cache = new Map<string, Lyrics | null>();

export async function findLyrics(title: string, artist: string, durationMs: number): Promise<Lyrics | null> {
  const c = cleanTrack(title, artist);
  const key = `${c.artist}|${c.title}|${Math.round(durationMs / 2000)}`.toLowerCase();
  if (cache.has(key)) return cache.get(key) ?? null;

  const params = new URLSearchParams({ track_name: c.title });
  if (c.artist) params.set("artist_name", c.artist);
  let items: LrcLibItem[] = [];
  try {
    const r = await fetchText(`https://lrclib.net/api/search?${params}`);
    if (r.status === 200) items = JSON.parse(r.body) as LrcLibItem[];
    if (!items.length && c.artist) {
      const r2 = await fetchText(`https://lrclib.net/api/search?q=${encodeURIComponent(`${c.artist} ${c.title}`)}`);
      if (r2.status === 200) items = JSON.parse(r2.body) as LrcLibItem[];
    }
  } catch {
    return null; // jangan simpan kegagalan jaringan agar bisa dicoba lagi
  }

  const dur = durationMs / 1000;
  const score = (i: LrcLibItem) => {
    let s = 0;
    if (i.syncedLyrics) s += 10;
    if (i.plainLyrics) s += 2;
    if (dur > 0 && i.duration) s -= Math.min(10, Math.abs(i.duration - dur));
    if (i.trackName.toLowerCase() === c.title.toLowerCase()) s += 3;
    return s;
  };
  const best = items
    .filter((i) => !(dur > 0 && i.duration && Math.abs(i.duration - dur) > 15))
    .sort((a, b) => score(b) - score(a))[0];

  let result: Lyrics | null = null;
  if (best) {
    result = {
      synced: best.syncedLyrics ? parseLrc(best.syncedLyrics) : [],
      plain: (best.plainLyrics ?? "").split(/\r?\n/).filter((l) => l.trim()),
      instrumental: !!best.instrumental,
    };
  }
  cache.set(key, result);
  return result;
}
