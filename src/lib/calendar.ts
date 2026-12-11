import { tr } from "./i18n.svelte";
import ICAL from "ical.js";
import { fetchText } from "./api";

export interface CalEvent {
  id: string;
  title: string;
  start: number;
  end: number;
  allDay: boolean;
  location: string;
  /** Alamat rapat daring (Zoom, Meet, Teams) bila ada. */
  link: string;
}

const MEETING =
  /https:\/\/(?:[a-z0-9-]+\.)*(?:zoom\.us|meet\.google\.com|teams\.microsoft\.com|teams\.live\.com|webex\.com|meet\.jit\.si|whereby\.com)\/[^\s<>"'\)\]]*/i;

/** Alamat rapat pertama yang ditemukan di antara isian acara. */
export function meetingLink(...fields: unknown[]): string {
  for (const f of fields) {
    const m = typeof f === "string" ? f.match(MEETING) : null;
    if (m) return m[0].replace(/[.,;]+$/, "");
  }
  return "";
}

/** Ubah isi file iCal menjadi daftar acara dalam rentang waktu (termasuk acara berulang). */
export function parseIcs(text: string, from: Date, to: Date): CalEvent[] {
  const root = new ICAL.Component(ICAL.parse(text));
  for (const tz of root.getAllSubcomponents("vtimezone")) {
    try {
      ICAL.TimezoneService.register(tz);
    } catch {
      /* zona waktu ganda: abaikan */
    }
  }
  const byUid = new Map<string, { master?: ICAL.Component; exceptions: ICAL.Component[] }>();
  for (const v of root.getAllSubcomponents("vevent")) {
    const uid = String(v.getFirstPropertyValue("uid") ?? Math.random());
    const entry = byUid.get(uid) ?? { exceptions: [] };
    if (v.hasProperty("recurrence-id")) entry.exceptions.push(v);
    else entry.master = v;
    byUid.set(uid, entry);
  }

  const out: CalEvent[] = [];
  const fromT = ICAL.Time.fromJSDate(from, true);
  const toT = ICAL.Time.fromJSDate(to, true);
  const push = (uid: string, ev: ICAL.Event, s: ICAL.Time, e: ICAL.Time) => {
    const start = s.toJSDate().getTime();
    let end = e ? e.toJSDate().getTime() : start;
    if (end < start) end = start;
    if (end < from.getTime() || start > to.getTime()) return;
    out.push({
      id: `${uid}@${start}`,
      title: ev.summary || tr("(Tanpa judul)"),
      start,
      end,
      allDay: s.isDate,
      location: ev.location || "",
      link: meetingLink(
        ev.component.getFirstPropertyValue("x-google-conference"),
        ev.component.getFirstPropertyValue("url"),
        ev.location,
        ev.description,
      ),
    });
  };

  for (const [uid, { master, exceptions }] of byUid) {
    try {
      if (!master) {
        for (const ex of exceptions) {
          const ev = new ICAL.Event(ex);
          push(uid, ev, ev.startDate, ev.endDate);
        }
        continue;
      }
      const ev = new ICAL.Event(master);
      for (const ex of exceptions) ev.relateException(ex);
      if (master.getFirstPropertyValue("status") === "CANCELLED") continue;
      if (ev.isRecurring()) {
        const it = ev.iterator();
        let next: ICAL.Time | null;
        let guard = 0;
        while ((next = it.next()) && guard++ < 50_000) {
          if (next.compare(toT) > 0) break;
          const occ = ev.getOccurrenceDetails(next);
          if (occ.endDate.compare(fromT) < 0) continue;
          if (occ.item.component.getFirstPropertyValue("status") === "CANCELLED") continue;
          push(uid, occ.item, occ.startDate, occ.endDate);
        }
      } else {
        push(uid, ev, ev.startDate, ev.endDate);
      }
    } catch {
      /* lewati acara yang rusak */
    }
  }
  return out.sort((a, b) => a.start - b.start);
}

let cached: { url: string; at: number; text: string } | null = null;

export async function loadIcs(url: string, force = false): Promise<string> {
  if (!force && cached && cached.url === url && Date.now() - cached.at < 20 * 60_000) return cached.text;
  const r = await fetchText(url);
  if (r.status === 404) throw new Error(tr("Alamat kalender tidak ditemukan"));
  if (r.status === 401 || r.status === 403) throw new Error(tr("Kalender tidak bisa diakses. Pakai alamat rahasia iCal."));
  if (r.status < 200 || r.status >= 300) throw new Error(tr("Kalender gagal dimuat (HTTP {code})", { code: r.status }));
  if (!r.body.includes("BEGIN:VCALENDAR")) throw new Error(tr("Alamat itu bukan file kalender iCal"));
  cached = { url, at: Date.now(), text: r.body };
  return r.body;
}

export function dayKey(d: Date) {
  return `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()}`;
}

/** Kelompokkan acara per hari lokal (acara beberapa hari muncul di setiap harinya). */
export function groupByDay(events: CalEvent[]): Map<string, CalEvent[]> {
  const m = new Map<string, CalEvent[]>();
  for (const e of events) {
    const d = new Date(e.start);
    d.setHours(0, 0, 0, 0);
    const last = new Date(e.allDay ? e.end - 1 : Math.max(e.start, e.end - 1));
    let guard = 0;
    while (d <= last && guard++ < 62) {
      const k = dayKey(d);
      const arr = m.get(k) ?? [];
      arr.push(e);
      m.set(k, arr);
      d.setDate(d.getDate() + 1);
    }
    if (guard === 0) {
      const k = dayKey(new Date(e.start));
      m.set(k, [...(m.get(k) ?? []), e]);
    }
  }
  return m;
}
