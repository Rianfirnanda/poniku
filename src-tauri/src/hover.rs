//! Memantau posisi kursor agar poni hanya "menangkap" klik di area poni sendiri.
//! Di luar area itu, klik tembus ke aplikasi di belakangnya.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, State};
use windows::Win32::Foundation::HWND;

use crate::{dropin, win};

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
    /// Letak poni di tepi atas: 0 paling kiri, 0,5 tengah, 1 paling kanan.
    pub pos: Mutex<f64>,
    /// Poni sedang menyingkir: klik tembus, muncul lagi bila kursor ditahan di tepi atas.
    pub tucked: AtomicBool,
    pub dragging: AtomicBool,
}

impl Default for HoverState {
    fn default() -> Self {
        Self {
            rect: Mutex::new(HitRect { x: (WIN_W - 220.0) / 2.0, y: 0.0, w: 220.0, h: 34.0 }),
            mascot: Mutex::new(None),
            ready: AtomicBool::new(false),
            user_hidden: AtomicBool::new(false),
            hide_fullscreen: AtomicBool::new(true),
            pos: Mutex::new(0.5),
            tucked: AtomicBool::new(false),
            dragging: AtomicBool::new(false),
        }
    }
}

impl HoverState {
    pub fn pos(&self) -> f64 {
        self.pos.lock().map(|p| *p).unwrap_or(0.5)
    }

    pub fn set_pos(&self, v: f64) {
        if let (true, Ok(mut p)) = (v.is_finite(), self.pos.lock()) {
            *p = v.clamp(0.0, 1.0);
        }
    }
}

fn notch_hwnd(app: &AppHandle) -> Option<HWND> {
    let raw = app.get_webview_window("main")?.hwnd().ok()?;
    Some(win::hwnd(raw.0 as isize))
}

/// Pindahkan poni. Mengembalikan letak pusatnya di dalam jendela.
#[tauri::command]
pub fn set_notch_position(app: AppHandle, pos: f64) -> Option<f64> {
    let st = app.state::<HoverState>();
    st.set_pos(pos);
    win::place_top(notch_hwnd(&app)?, WIN_W, WIN_H, st.pos()).map(|p| p.cx)
}

/// Posisi baru setelah diseret `dx` piksel; menempel ke tengah bila sudah dekat.
fn dragged(start: f64, dx: i32, width: i32) -> f64 {
    let w = f64::from(width.max(1));
    let pos = (start + f64::from(dx) / w).clamp(0.0, 1.0);
    if (pos - 0.5).abs() * w < 16.0 {
        0.5
    } else {
        pos
    }
}

/// Poni mengikuti kursor selama tombol mouse ditahan, lalu posisi akhirnya dikirim ke tampilan.
#[tauri::command]
pub fn drag_notch(app: AppHandle) {
    if app.state::<HoverState>().dragging.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let st = app.state::<HoverState>();
        let start = st.pos();
        let mut end = start;
        if let (Some(h), Some((x0, _)), Some(width)) = (notch_hwnd(&app), win::cursor(), win::primary_width()) {
            while win::primary_button_down() {
                if let Some((x, _)) = win::cursor() {
                    st.set_pos(dragged(start, x - x0, width));
                    if let Some(p) = win::place_top(h, WIN_W, WIN_H, st.pos()) {
                        end = p.pos;
                        let _ = app.emit_to("main", "notch-cx", p.cx);
                    }
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        st.set_pos(end);
        st.dragging.store(false, Ordering::SeqCst);
        let _ = app.emit_to("main", "notch-dragged", st.pos());
    });
}

/// Saat poni menyingkir, kursor harus ditahan sebentar di tepi atas. Mengeklik di sana
/// (memilih tab) membatalkannya sampai kursor pergi dulu. Menyeret file ke sana, dengan
/// tombol yang sudah ditahan sejak dari tempat lain, tetap memunculkannya.
#[derive(Default)]
struct Dwell {
    ticks: u32,
    clicked: bool,
    /// Tombol mouse pada putaran sebelumnya.
    down: bool,
}

/// 14 putaran, sekitar 0,35 detik.
const DWELL_TICKS: u32 = 14;

impl Dwell {
    fn step(&mut self, at_edge: bool, button: bool) -> bool {
        let pressed = button && !self.down;
        self.down = button;
        if !at_edge {
            self.reset(button);
        } else if pressed {
            self.clicked = true;
            self.ticks = 0;
        } else if !self.clicked {
            self.ticks += 1;
        }
        self.ticks >= DWELL_TICKS
    }

    fn reset(&mut self, button: bool) {
        *self = Self { down: button, ..Self::default() };
    }
}

#[tauri::command]
pub fn set_hit_rect(state: State<HoverState>, rect: HitRect, tucked: Option<bool>) {
    if let Ok(mut r) = state.rect.lock() {
        *r = rect;
    }
    state.tucked.store(tucked.unwrap_or(false), Ordering::SeqCst);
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
    let mut cx = WIN_W / 2.0;
    let mut covered = false;
    let mut sent_covered = None;
    let mut dwell = Dwell::default();
    let mut handle: Option<HWND> = None;

    loop {
        std::thread::sleep(Duration::from_millis(25));
        tick += 1;
        // Diambil sekali saja: bertanya ke Tauri menunggu utas jendela, yang sibuk
        // selama file diseret keluar.
        let h = match handle {
            Some(h) => h,
            None => {
                let Some(h) = notch_hwnd(&app) else { continue };
                *handle.insert(h)
            }
        };
        let st = app.state::<HoverState>();
        // Tampilan membuat jendela anaknya belakangan, jadi penerima file dipasang berkala.
        if tick % 40 == 5 {
            let (a, raw) = (app.clone(), h.0 as isize);
            let _ = app.run_on_main_thread(move || dropin::attach(&a, win::hwnd(raw)));
        }

        let dragging = st.dragging.load(Ordering::SeqCst);
        if tick % 40 == 1 && !dragging {
            if let Some(p) = win::place_top(h, WIN_W, WIN_H, st.pos()) {
                cx = p.cx;
                let _ = app.emit_to("main", "notch-cx", cx);
            }
        }
        if tick.is_multiple_of(10) && !dragging {
            covered = win::foreground_under(h, cx).unwrap_or(covered);
            // Dikirim ulang berkala untuk tampilan yang baru selesai dimuat.
            if sent_covered != Some(covered) || tick.is_multiple_of(80) {
                let _ = app.emit_to("main", "covered", covered);
                sent_covered = Some(covered);
            }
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

        let tucked = st.tucked.load(Ordering::SeqCst);
        let (inside, on_mascot) = if shown {
            match (win::cursor(), win::window_rect(h), st.rect.lock().ok().map(|r| *r)) {
                (Some((cx, cy)), Some(wr), Some(r)) => {
                    let s = win::scale_for(h);
                    let lx = (cx - wr.left) as f64 / s;
                    let ly = (cy - wr.top) as f64 / s;
                    let pad = 3.0;
                    let in_x = lx >= r.x - pad && lx <= r.x + r.w + pad;
                    let button = win::primary_button_down();
                    let inside = if dragging {
                        true
                    } else if tucked && !last_inside {
                        // Jendela yang digeser ke tepi atas (Snap) tidak ikut memunculkan poni.
                        let at_edge = in_x && (-40.0..=3.0).contains(&ly) && !(button && win::moving_window());
                        dwell.step(at_edge, button)
                    } else {
                        dwell.reset(button);
                        // Poni yang baru muncul butuh jangkauan setinggi poni kecil.
                        let reach = if tucked { r.h.max(34.0) } else { r.h };
                        in_x && ly >= r.y - 40.0 && ly <= r.y + reach + pad
                    };
                    let m = st.mascot.lock().ok().and_then(|m| *m);
                    let on_mascot = !inside && !tucked && m.is_some_and(|m| contains(&m, lx, ly, 2.0));
                    (inside, on_mascot)
                }
                _ => (false, false),
            }
        } else {
            (false, false)
        };

        win::enforce_style(h, tucked || !(inside || on_mascot));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muncul_setelah_kursor_ditahan() {
        let mut d = Dwell::default();
        for _ in 1..DWELL_TICKS {
            assert!(!d.step(true, false));
        }
        assert!(d.step(true, false));
    }

    #[test]
    fn mengeklik_tab_tidak_memunculkan_poni() {
        let mut d = Dwell::default();
        assert!(!d.step(true, false));
        assert!(!d.step(true, true));
        // Kursor tetap di situ setelah mengeklik: poni tetap menyingkir.
        for _ in 0..100 {
            assert!(!d.step(true, false));
        }
        // Setelah pergi lalu kembali, bisa dimunculkan lagi.
        d.step(false, false);
        assert!((0..DWELL_TICKS).any(|_| d.step(true, false)));
    }

    #[test]
    fn menyeret_file_ke_atas_memunculkan_poni() {
        let mut d = Dwell::default();
        // Tombol ditekan di bawah, lalu diseret ke tepi atas sambil tetap ditahan.
        assert!(!d.step(false, true));
        assert!((0..DWELL_TICKS).any(|_| d.step(true, true)));
    }

    #[test]
    fn seretan_menempel_ke_tengah() {
        assert_eq!(dragged(0.5, 5, 1366), 0.5);
        assert_eq!(dragged(0.2, 405, 1366), 0.5);
        assert!(dragged(0.5, -300, 1366) < 0.3);
        assert_eq!(dragged(0.5, 5000, 1366), 1.0);
    }
}
