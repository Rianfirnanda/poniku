//! Memantau volume, mikrofon, dan kecerahan supaya poni bisa menampilkan indikatornya.
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::audio::{self, Endpoint};
use crate::brightness;

#[derive(Serialize, Clone)]
struct Osd {
    kind: &'static str,
    value: u8,
    muted: bool,
}

fn show(app: &AppHandle, kind: &'static str, value: u8, muted: bool) {
    let _ = app.emit_to("main", "osd", Osd { kind, value, muted });
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        audio::com_init();
        let mut speaker = Endpoint::speaker();
        let mut mic = Endpoint::mic();
        let mut volume = speaker.as_ref().and_then(Endpoint::level);
        let mut mic_muted = mic.as_ref().and_then(Endpoint::level).map(|l| l.muted);
        let mut bright = brightness::get();
        let mut tick = 0u32;
        loop {
            std::thread::sleep(Duration::from_millis(150));
            tick = tick.wrapping_add(1);
            // Perangkat bisa berganti (headset dicolok): buka ulang tiap sekitar 2 detik.
            if tick % 14 == 0 {
                let fresh = Endpoint::speaker();
                if fresh.as_ref().map(|e| &e.id) != speaker.as_ref().map(|e| &e.id) {
                    // Perangkat baru punya volume sendiri, bukan perubahan oleh pengguna.
                    volume = fresh.as_ref().and_then(Endpoint::level);
                }
                speaker = fresh;
                mic = Endpoint::mic();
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

            if tick % 2 == 0 {
                let now = brightness::get();
                if let (Some(old), Some(new)) = (bright, now) {
                    if old != new {
                        show(&app, "brightness", new, false);
                    }
                }
                bright = now.or(bright);
            }
        }
    });
}
