//! Riwayat clipboard (hanya di memori, tidak disimpan ke disk) dan salin teks.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};
use windows::core::w;
use windows::Win32::System::DataExchange::{
    GetClipboardSequenceNumber, IsClipboardFormatAvailable, RegisterClipboardFormatW,
};

const MAX_ITEMS: usize = 25;
const MAX_LEN: usize = 20_000;

pub struct ClipState {
    pub items: Mutex<Vec<String>>,
    pub enabled: AtomicBool,
}

impl Default for ClipState {
    fn default() -> Self {
        Self { items: Mutex::new(Vec::new()), enabled: AtomicBool::new(true) }
    }
}

fn excluded() -> bool {
    // Pengelola kata sandi menandai isi clipboard agar tidak direkam riwayat.
    unsafe {
        let a = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
        let b = RegisterClipboardFormatW(w!("Clipboard Viewer Ignore"));
        (a != 0 && IsClipboardFormatAvailable(a).is_ok()) || (b != 0 && IsClipboardFormatAvailable(b).is_ok())
    }
}

pub fn read_text() -> Option<String> {
    for _ in 0..5 {
        if let Ok(mut c) = arboard::Clipboard::new() {
            match c.get_text() {
                Ok(t) => return Some(t),
                Err(arboard::Error::ContentNotAvailable) => return None,
                Err(_) => {}
            }
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    None
}

pub fn write_text(text: &str) -> Result<(), String> {
    let mut last = String::new();
    for _ in 0..5 {
        match arboard::Clipboard::new().and_then(|mut c| c.set_text(text.to_string())) {
            Ok(()) => return Ok(()),
            Err(e) => last = e.to_string(),
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    Err(last)
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut seq = unsafe { GetClipboardSequenceNumber() };
        loop {
            std::thread::sleep(crate::eco::stretch(Duration::from_millis(500)));
            let now = unsafe { GetClipboardSequenceNumber() };
            if now == seq {
                continue;
            }
            seq = now;
            let st = app.state::<ClipState>();
            if !st.enabled.load(Ordering::SeqCst) || excluded() {
                continue;
            }
            let Some(text) = read_text() else { continue };
            if text.trim().is_empty() {
                continue;
            }
            let text: String = text.chars().take(MAX_LEN).collect();
            let snapshot = {
                let Ok(mut items) = st.items.lock() else { continue };
                items.retain(|t| *t != text);
                items.insert(0, text);
                items.truncate(MAX_ITEMS);
                items.clone()
            };
            let _ = app.emit("clip-history", snapshot);
        }
    });
}

#[tauri::command]
pub fn clip_history(state: State<ClipState>) -> Vec<String> {
    state.items.lock().map(|g| g.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn clip_clear(app: AppHandle, state: State<ClipState>) {
    if let Ok(mut g) = state.items.lock() {
        g.clear();
    }
    let _ = app.emit("clip-history", Vec::<String>::new());
}

#[tauri::command]
pub fn clip_remove(app: AppHandle, state: State<ClipState>, index: usize) {
    let snap = state.items.lock().map(|mut g| {
        if index < g.len() {
            g.remove(index);
        }
        g.clone()
    });
    if let Ok(s) = snap {
        let _ = app.emit("clip-history", s);
    }
}

#[tauri::command]
pub fn clip_set_enabled(app: AppHandle, state: State<ClipState>, on: bool) {
    state.enabled.store(on, Ordering::SeqCst);
    if !on {
        clip_clear(app, state);
    }
}

#[tauri::command]
pub fn copy_text(text: String) -> Result<(), String> {
    write_text(&text)
}

#[tauri::command]
pub fn read_clipboard() -> Option<String> {
    read_text()
}
