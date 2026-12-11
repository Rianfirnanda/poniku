//! Panel Kontrol: volume, mikrofon, kecerahan, Wi-Fi, Bluetooth, tetap menyala, kunci layar.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::OnceLock;

use serde::Serialize;
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Win32::System::Power::{
    SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
};
use windows::Win32::System::Shutdown::LockWorkStation;

use crate::audio::{self, Endpoint, Level};
use crate::brightness;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Controls {
    volume: Option<Level>,
    mic: Option<Level>,
    brightness: Option<u8>,
    keep_awake: bool,
    wifi: Option<bool>,
    bluetooth: Option<bool>,
}

static AWAKE: AtomicBool = AtomicBool::new(false);

/// Status "jangan tidur" melekat pada thread yang memintanya,
/// jadi dipegang satu thread yang hidup selama aplikasi berjalan.
fn awake_thread() -> &'static Sender<bool> {
    static TX: OnceLock<Sender<bool>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = channel::<bool>();
        std::thread::spawn(move || {
            for on in rx {
                let flags = if on {
                    ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
                } else {
                    ES_CONTINUOUS
                };
                unsafe { SetThreadExecutionState(flags) };
            }
        });
        tx
    })
}

fn radio(kind: RadioKind) -> Option<Radio> {
    let list = Radio::GetRadiosAsync().ok()?.get().ok()?;
    list.into_iter().find(|r| r.Kind().is_ok_and(|k| k == kind))
}

fn radio_on(kind: RadioKind) -> Option<bool> {
    radio(kind)?.State().ok().map(|s| s == RadioState::On)
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        audio::com_init();
        f()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn controls_state() -> Result<Controls, String> {
    blocking(|| Controls {
        volume: Endpoint::speaker().and_then(|e| e.level()),
        mic: Endpoint::mic().and_then(|e| e.level()),
        brightness: brightness::get(),
        keep_awake: AWAKE.load(Ordering::SeqCst),
        wifi: radio_on(RadioKind::WiFi),
        bluetooth: radio_on(RadioKind::Bluetooth),
    })
    .await
}

#[tauri::command]
pub async fn set_volume(value: u8) -> Result<(), String> {
    blocking(move || {
        let e = Endpoint::speaker().ok_or("NO_SPEAKER")?;
        // Menggeser volume sekaligus membatalkan bisu, seperti di Windows.
        if value > 0 {
            let _ = e.set_mute(false);
        }
        e.set_volume(value)
    })
    .await?
}

#[tauri::command]
pub async fn set_speaker_mute(muted: bool) -> Result<(), String> {
    blocking(move || Endpoint::speaker().ok_or("NO_SPEAKER")?.set_mute(muted)).await?
}

#[tauri::command]
pub async fn set_mic_muted(muted: bool) -> Result<(), String> {
    blocking(move || audio::set_mic_mute(muted)).await?
}

/// Balik status bisu mikrofon; mengembalikan status barunya.
pub fn toggle_mic_now() -> Result<bool, String> {
    audio::com_init();
    let muted = Endpoint::mic().and_then(|e| e.level()).ok_or("NO_MIC")?.muted;
    audio::set_mic_mute(!muted)?;
    Ok(!muted)
}

#[tauri::command]
pub async fn toggle_mic() -> Result<bool, String> {
    blocking(toggle_mic_now).await?
}

#[tauri::command]
pub async fn set_brightness(value: u8) -> Result<(), String> {
    blocking(move || brightness::set(value)).await?
}

#[tauri::command]
pub fn set_keep_awake(on: bool) {
    AWAKE.store(on, Ordering::SeqCst);
    let _ = awake_thread().send(on);
}

#[tauri::command]
pub async fn set_radio(kind: String, on: bool) -> Result<(), String> {
    blocking(move || {
        let kind = match kind.as_str() {
            "wifi" => RadioKind::WiFi,
            "bluetooth" => RadioKind::Bluetooth,
            _ => return Err("jenis tidak dikenal".to_string()),
        };
        let r = radio(kind).ok_or("UNSUPPORTED")?;
        let want = if on { RadioState::On } else { RadioState::Off };
        r.SetStateAsync(want).and_then(|op| op.get()).map_err(|e| e.message())?;
        Ok(())
    })
    .await?
}

#[tauri::command]
pub fn lock_screen() -> Result<(), String> {
    unsafe { LockWorkStation() }.map_err(|e| e.message())
}

/// Buka alat potong layar bawaan Windows.
#[tauri::command]
pub fn take_screenshot() -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg("ms-screenclip:")
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uji manual: hanya membaca keadaan laptop, tidak mengubah apa pun.
    #[test]
    #[ignore]
    fn membaca_keadaan_laptop() {
        audio::com_init();
        println!("speaker: {:?}", Endpoint::speaker().and_then(|e| e.level()));
        println!("mikrofon: {:?}", Endpoint::mic().and_then(|e| e.level()));
        println!("kecerahan: {:?}", brightness::get());
        println!("wifi: {:?}", radio_on(RadioKind::WiFi));
        println!("bluetooth: {:?}", radio_on(RadioKind::Bluetooth));
        assert!(Endpoint::speaker().and_then(|e| e.level()).is_some());
    }

    /// Uji manual: mengubah volume, mikrofon, dan kecerahan sedikit, lalu mengembalikannya persis.
    #[test]
    #[ignore]
    fn mengubah_lalu_memulihkan() {
        audio::com_init();
        let s = Endpoint::speaker().unwrap();
        let before = s.level().unwrap();
        let probe = if before.value >= 50 { before.value - 3 } else { before.value + 3 };
        s.set_volume(probe).unwrap();
        let mid = s.level().unwrap();
        s.set_volume(before.value).unwrap();
        s.set_mute(before.muted).unwrap();
        println!("volume {} -> {} -> {}", before.value, mid.value, s.level().unwrap().value);
        assert!(mid.value.abs_diff(probe) <= 1);

        let m = Endpoint::mic().unwrap().level().unwrap();
        audio::set_mic_mute(!m.muted).unwrap();
        let flipped = Endpoint::mic().unwrap().level().unwrap().muted;
        audio::set_mic_mute(m.muted).unwrap();
        println!("mikrofon bisu {} -> {} -> {}", m.muted, flipped, Endpoint::mic().unwrap().level().unwrap().muted);
        assert_eq!(flipped, !m.muted);

        let b = brightness::get().unwrap();
        let probe = if b >= 50 { b - 5 } else { b + 5 };
        brightness::set(probe).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(400));
        let mid = brightness::get().unwrap();
        brightness::set(b).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(400));
        println!("kecerahan {b} -> {mid} -> {:?}", brightness::get());
        assert_eq!(mid, probe);
        assert_eq!(brightness::get(), Some(b));
    }
}
