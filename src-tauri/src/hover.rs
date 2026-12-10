//! Memantau posisi kursor agar poni hanya "menangkap" klik di area poni sendiri.
//! Di luar area itu, klik tembus ke aplikasi di belakangnya.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::win;

/// Ukuran jendela transparen poni (satuan logis).
pub const WIN_W: f64 = 760.0;
pub const WIN_H: f64 = 620.0;

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct HitRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub struct HoverState {
    pub rect: Mutex<HitRect>,
    /// Area tokoh maskot di bawah poni: bisa diklik, tetapi tidak membuka poni.
    pub mascot: Mutex<Option<HitRect>>,
    pub ready: AtomicBool,
    pub user_hidden: AtomicBool,
    pub hide_fullscreen: AtomicBool,
}

impl Default for HoverState {
    fn default() -> Self {
        Self {
            rect: Mutex::new(HitRect { x: (WIN_W - 220.0) / 2.0, y: 0.0, w: 220.0, h: 34.0 }),
            mascot: Mutex::new(None),
            ready: AtomicBool::new(false),
            user_hidden: AtomicBool::new(false),
            hide_fullscreen: AtomicBool::new(true),
        }
    }
}

#[tauri::command]
pub fn set_hit_rect(state: State<HoverState>, rect: HitRect) {
    if let Ok(mut r) = state.rect.lock() {
        *r = rect;
    }
}

#[tauri::command]
pub fn set_mascot_rect(state: State<HoverState>, rect: Option<HitRect>) {
    if let Ok(mut r) = state.mascot.lock() {
        *r = rect;
    }
}

fn contains(r: &HitRect, x: f64, y: f64, pad: f64) -> bool {
    x >= r.x - pad && x <= r.x + r.w + pad && y >= r.y - pad && y <= r.y + r.h + pad
}

#[tauri::command]
pub fn notch_ready(state: State<HoverState>) {
    state.ready.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub fn set_hide_fullscreen(state: State<HoverState>, on: bool) {
    state.hide_fullscreen.store(on, Ordering::SeqCst);
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || run(app));
}

fn run(app: AppHandle) {
    let mut last_inside = false;
    let mut last_mascot = false;
    let mut shown = false;
    let mut tick: u64 = 0;
    let mut fullscreen = false;

    loop {
        std::thread::sleep(Duration::from_millis(25));
        tick += 1;
        let Some(window) = app.get_webview_window("main") else { continue };
        let Ok(raw) = window.hwnd() else { continue };
        let h = win::hwnd(raw.0 as isize);
        let st = app.state::<HoverState>();

        if tick % 40 == 1 {
            win::place_top_center(h, WIN_W, WIN_H);
        }
        if tick.is_multiple_of(12) {
            fullscreen = st.hide_fullscreen.load(Ordering::SeqCst) && win::foreground_fullscreen(h);
        }
        let want_visible = st.ready.load(Ordering::SeqCst)
            && !st.user_hidden.load(Ordering::SeqCst)
            && !fullscreen;

        if want_visible != shown || (want_visible && tick.is_multiple_of(80) && !win::is_visible(h)) {
            if want_visible {
                win::show_no_activate(h);
                win::keep_topmost(h);
            } else {
                win::hide(h);
            }
            shown = want_visible;
        } else if want_visible && tick.is_multiple_of(80) {
            win::keep_topmost(h);
        }

        let (inside, on_mascot) = if shown {
            match (win::cursor(), win::window_rect(h), st.rect.lock().ok().map(|r| *r)) {
                (Some((cx, cy)), Some(wr), Some(r)) => {
                    let s = win::scale_for(h);
                    let lx = (cx - wr.left) as f64 / s;
                    let ly = (cy - wr.top) as f64 / s;
                    let pad = 3.0;
                    let inside = lx >= r.x - pad && lx <= r.x + r.w + pad && ly >= r.y - 40.0 && ly <= r.y + r.h + pad;
                    let m = st.mascot.lock().ok().and_then(|m| *m);
                    let on_mascot = !inside && m.is_some_and(|m| contains(&m, lx, ly, 2.0));
                    (inside, on_mascot)
                }
                _ => (false, false),
            }
        } else {
            (false, false)
        };

        win::enforce_style(h, !(inside || on_mascot));
        if inside != last_inside {
            let _ = app.emit_to("main", "pointer", inside);
            last_inside = inside;
        }
        if on_mascot != last_mascot {
            let _ = app.emit_to("main", "mascot-pointer", on_mascot);
            last_mascot = on_mascot;
        }
    }
}
