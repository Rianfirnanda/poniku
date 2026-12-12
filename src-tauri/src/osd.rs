//! Memantau volume, mikrofon, dan kecerahan supaya poni bisa menampilkan indikatornya.
//! Volume dan mikrofon diberi tahu Windows saat berubah. Kecerahan tidak punya pemberitahuan,
//! jadi dibaca berkala dan perlahan.
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::audio::{self, Endpoint};
use crate::{brightness, eco};

#[derive(Serialize, Clone)]
struct Osd {
    kind: &'static str,
    value: u8,
    muted: bool,
}

fn show(app: &AppHandle, kind: &'static str, value: u8, muted: bool) {
    let _ = app.emit_to("main", "osd", Osd { kind, value, muted });
}

/// Selang membaca kecerahan, sekaligus jaring pengaman bila ada pemberitahuan yang terlewat.
const POLL: Duration = Duration::from_millis(500);
/// Bila perangkat menolak mengirim pemberitahuan, kembali membaca rapat seperti dulu.
const POLL_NO_EVENTS: Duration = Duration::from_millis(150);
/// Perangkat bawaan bisa berganti (headset dicolok), jadi diperiksa berkala.
const DEVICES: Duration = Duration::from_secs(3);
/// Menggeser penggeser volume mengirim puluhan pemberitahuan; digabung dalam jeda ini.
const COALESCE: Duration = Duration::from_millis(40);

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        audio::com_init();
        let (tx, rx) = mpsc::channel::<()>();
        let mut speaker = Endpoint::speaker();
        let mut mic = Endpoint::mic();
        let mut speaker_watch = speaker.as_ref().and_then(|e| e.watch(tx.clone()));
        let mut mic_watch = mic.as_ref().and_then(|e| e.watch(tx.clone()));
        let mut volume = speaker.as_ref().and_then(Endpoint::level);
        let mut mic_muted = mic.as_ref().and_then(Endpoint::level).map(|l| l.muted);
        let mut bright = brightness::get();
        let mut devices_at = Instant::now();
        loop {
            let covered = (speaker.is_none() || speaker_watch.is_some()) && (mic.is_none() || mic_watch.is_some());
            let wait = if covered { eco::stretch(POLL) } else { POLL_NO_EVENTS };
            if rx.recv_timeout(wait).is_ok() {
                std::thread::sleep(COALESCE);
                while rx.try_recv().is_ok() {}
            }

            if devices_at.elapsed() >= DEVICES {
                devices_at = Instant::now();
                let fresh = Endpoint::speaker();
                if fresh.as_ref().map(|e| &e.id) != speaker.as_ref().map(|e| &e.id) {
                    // Perangkat baru punya volume sendiri, bukan perubahan oleh pengguna.
                    volume = fresh.as_ref().and_then(Endpoint::level);
                    speaker_watch.take();
                    speaker_watch = fresh.as_ref().and_then(|e| e.watch(tx.clone()));
                    speaker = fresh;
                }
                let fresh = Endpoint::mic();
                if fresh.as_ref().map(|e| &e.id) != mic.as_ref().map(|e| &e.id) {
                    mic_watch.take();
                    mic_watch = fresh.as_ref().and_then(|e| e.watch(tx.clone()));
                    mic = fresh;
                }
            }

            let now = speaker.as_ref().and_then(Endpoint::level);
            if let (Some(old), Some(new)) = (volume, now) {
                if old != new {
                    show(&app, "volume", new.value, new.muted);
                }
            }
            volume = now.or(volume);

            let now = mic.as_ref().and_then(Endpoint::level).map(|l| l.muted);
            if let (Some(old), Some(new)) = (mic_muted, now) {
                if old != new {
                    show(&app, "mic", 0, new);
                }
            }
            if now != mic_muted && now.is_some() {
                let _ = app.emit_to("main", "mic-muted", now.unwrap_or(false));
                mic_muted = now;
            }

            let now = brightness::get();
            if let (Some(old), Some(new)) = (bright, now) {
                if old != new {
                    show(&app, "brightness", new, false);
                }
            }
            bright = now.or(bright);
        }
    });
}
