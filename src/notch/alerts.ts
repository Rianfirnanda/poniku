// Popup yang datang dari luar poni: notifikasi Windows, unduhan selesai,
// pengingat rapat, dan istirahat mata.
import { tr } from "../lib/i18n.svelte";
import { invoke, listen, openUrl } from "../lib/api";
import { loadIcs, parseIcs, type CalEvent } from "../lib/calendar";
import { clock, fileSize } from "../lib/format";
import { chime } from "../lib/sound";
import { showToast, store } from "./state.svelte";

export interface WinNotification {
  id: number;
  app: string;
  appId: string;
  title: string;
  body: string;
  icon: string | null;
}

export function notificationPopup(n: WinNotification) {
  if (!store.settings.winNotifications) return;
  const hide = store.settings.hideNotificationText;
  const title = hide ? tr("Pesan baru") : n.title || n.body;
  showToast(
    {
      icon: "bell",
      app: n.app || tr("Notifikasi"),
      image: n.icon ?? undefined,
      title,
      body: hide ? "" : n.title ? n.body : "",
      actions: n.appId
        ? [{ label: tr("Buka"), primary: true, run: () => invoke("open_app", { appId: n.appId }).catch(() => {}) }]
        : [],
    },
    6500,
  );
}

export function downloadPopup(file: { path: string; name: string; size: number }) {
  if (!store.settings.downloadAlerts) return;
  const { path, name, size } = file;
  showToast(
    {
      icon: "download",
      app: tr("Unduhan selesai"),
      title: name,
      body: fileSize(size),
      actions: [
        { label: tr("Buka"), primary: true, run: () => invoke("open_path", { path }).catch(() => {}) },
        { label: tr("Folder"), run: () => invoke("reveal_path", { path }).catch(() => {}) },
      ],
    },
    8000,
  );
}

const LEAD = 5 * 60_000;

/** Acara yang mulai paling lama 5 menit lagi dan belum diingatkan. */
export function dueMeetings(events: CalEvent[], now: number, reminded: Set<string>) {
  return events.filter((e) => !e.allDay && e.start - now <= LEAD && e.start - now > -60_000 && !reminded.has(e.id));
}

const reminded = new Set<string>();

async function checkMeetings() {
  const url = store.settings.icalUrl.trim();
  if (!url || !store.settings.meetingReminder) return;
  const text = await loadIcs(url).catch(() => "");
  if (!text) return;
  const now = Date.now();
  for (const e of dueMeetings(parseIcs(text, new Date(now - 60_000), new Date(now + LEAD)), now, reminded)) {
    reminded.add(e.id);
    const mins = Math.round((e.start - now) / 60_000);
    if (store.settings.chime) chime("soft");
    showToast(
      {
        icon: "calendar",
        app: tr("Pengingat rapat"),
        title: e.title,
        body: `${clock(new Date(e.start))}, ${mins > 0 ? tr("{n} menit lagi", { n: mins }) : tr("sekarang")}`,
        actions: e.link
          ? [{ label: tr("Gabung rapat"), primary: true, run: () => openUrl(e.link).catch(() => {}) }]
          : [
              {
                label: tr("Lihat kalender"),
                run: () => {
                  store.panel = "calendar";
                  store.open = true;
                },
              },
            ],
      },
      60_000,
    );
  }
}

let restSince = Date.now();
let lastTick = Date.now();

function eyeRest() {
  const now = Date.now();
  const every = store.settings.eyeRestMin;
  // Laptop baru bangun dari tidur: mata sudah beristirahat.
  if (!every || now - lastTick > 120_000) restSince = now;
  lastTick = now;
  if (every && now - restSince >= every * 60_000) {
    restSince = now;
    showToast({ icon: "eye", title: tr("Istirahatkan mata sebentar"), body: tr("Lihat benda yang jauh selama 20 detik."), tone: "green" }, 20_000);
  }
}

export async function initAlerts() {
  const offs = [
    await listen<WinNotification>("win-notification", (e) => notificationPopup(e.payload)),
    await listen<{ path: string; name: string; size: number }>("download-done", (e) => downloadPopup(e.payload)),
  ];
  const meetings = setInterval(() => checkMeetings().catch(() => {}), 30_000);
  const rest = setInterval(eyeRest, 15_000);
  checkMeetings().catch(() => {});
  return () => {
    offs.forEach((f) => f());
    clearInterval(meetings);
    clearInterval(rest);
  };
}
