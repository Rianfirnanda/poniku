//! Memantau posisi kursor agar poni hanya "menangkap" klik di area poni sendiri.
//! Di luar area itu, klik tembus ke aplikasi di belakangnya.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, State};
use windows::Win32::Foundation::{HWND, RECT};

use crate::{dropin, eco, win};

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

/// Letak jendela poni di layar, untuk mengubah koordinat layar menjadi koordinat jendela
/// tanpa bertanya ke Tauri (yang harus menunggu utas jendela).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Origin {
    pub left: i32,
    pub top: i32,
    pub scale: f64,
}

pub struct HoverState {
    pub origin: Mutex<Option<Origin>>,
    pub rect: Mutex<HitRect>,
    /// Area tokoh maskot di bawah poni: bisa diklik, tetapi tidak membuka poni.
    pub mascot: Mutex<Option<HitRect>>,
    pub ready: AtomicBool,
    /// Bertambah setiap kali tampilan menyatakan siap (termasuk dimuat ulang),
    /// agar keadaan terkini dikirim sekali lagi kepadanya.
    pub ready_epoch: AtomicU32,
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
            origin: Mutex::new(None),
            rect: Mutex::new(HitRect { x: (WIN_W - 220.0) / 2.0, y: 0.0, w: 220.0, h: 34.0 }),
            mascot: Mutex::new(None),
            ready: AtomicBool::new(false),
            ready_epoch: AtomicU32::new(0),
            user_hidden: AtomicBool::new(false),
            hide_fullscreen: AtomicBool::new(true),
            pos: Mutex::new(0.5),
            tucked: AtomicBool::new(false),
            dragging: AtomicBool::new(false),
        }
    }
}

impl HoverState {
    pub fn origin(&self) -> Option<Origin> {
        self.origin.lock().ok().and_then(|o| *o)
    }

    fn set_origin(&self, o: Origin) {
        if let Ok(mut cur) = self.origin.lock() {
            *cur = Some(o);
        }
    }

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
    held_ms: u32,
    clicked: bool,
    /// Kursor sudah berada di tepi atas pada pengamatan sebelumnya.
    edge: bool,
    /// Tombol mouse pada pengamatan sebelumnya.
    down: bool,
}

/// Lama kursor ditahan di tepi atas sebelum poni muncul.
const DWELL_MS: u32 = 350;

impl Dwell {
    /// `dt_ms` adalah waktu sejak pengamatan sebelumnya.
    fn step(&mut self, at_edge: bool, button: bool, dt_ms: u32) -> bool {
        let pressed = button && !self.down;
        self.down = button;
        if !at_edge {
            self.reset(button);
        } else if pressed {
            self.clicked = true;
            self.held_ms = 0;
            self.edge = true;
        } else {
            // Hitungan dimulai dari pengamatan pertama di tepi, bukan dari jeda sebelumnya:
            // kursor bisa saja baru tiba di tengah jeda itu.
            if self.edge && !self.clicked {
                self.held_ms = self.held_ms.saturating_add(dt_ms);
            }
            self.edge = true;
        }
        self.held_ms >= DWELL_MS
    }

    fn reset(&mut self, button: bool) {
        *self = Self { down: button, ..Self::default() };
    }

    /// Sedang menghitung lama kursor ditahan, jadi pemantau perlu tetap rapat.
    fn counting(&self) -> bool {
        self.edge && !self.clicked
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
    state.ready_epoch.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
pub fn set_hide_fullscreen(state: State<HoverState>, on: bool) {
    state.hide_fullscreen.store(on, Ordering::SeqCst);
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || run(app));
}

/// Selang antar putaran pemantau: rapat selama kursor bergerak atau ada yang ditunggu,
/// jarang saat kursor diam, dan lebih jarang lagi saat poni tidak tampil.
const FAST: Duration = Duration::from_millis(25);
const CALM: Duration = Duration::from_millis(80);
const HIDDEN: Duration = Duration::from_millis(200);
/// Kursor harus diam selama ini sebelum putaran dijarangkan.
const SETTLE: Duration = Duration::from_millis(400);

/// Saat laptop sibuk atau Penghemat Baterai menyala, putaran dijarangkan lagi.
const FAST_ECO: Duration = Duration::from_millis(40);
const CALM_ECO: Duration = Duration::from_millis(160);
const HIDDEN_ECO: Duration = Duration::from_millis(400);

fn pace(shown: bool, busy: bool, still: Duration, eco: bool) -> Duration {
    let (fast, calm, hidden) = if eco { (FAST_ECO, CALM_ECO, HIDDEN_ECO) } else { (FAST, CALM, HIDDEN) };
    if !shown {
        hidden
    } else if busy || still < SETTLE {
        fast
    } else {
        calm
    }
}

/// Pekerjaan berkala diukur dengan jam, bukan hitungan putaran, karena selang putaran berubah-ubah.
#[derive(Default)]
struct Every(Option<Instant>);

impl Every {
    /// True bila belum pernah dijalankan atau sudah `period` sejak terakhir kali.
    fn due(&mut self, now: Instant, period: Duration) -> bool {
        let due = self.0.is_none_or(|last| now.saturating_duration_since(last) >= period);
        if due {
            self.0 = Some(now);
        }
        due
    }

    /// Jalankan pada pemeriksaan berikutnya.
    fn soon(&mut self) {
        self.0 = None;
    }
}

/// Letak jendela poni dan skala layarnya. Jarang berubah, jadi dibaca sesekali saja
/// dan setiap kali jendela digeser.
struct Geo {
    rect: RECT,
    scale: f64,
    read_at: Instant,
    generation: u64,
}

const GEO_TTL: Duration = Duration::from_millis(750);

impl Geo {
    /// Baca letak jendela dan umumkan ke `st` agar perintah lain bisa memakainya.
    fn read(st: &HoverState, h: HWND, now: Instant) -> Option<Self> {
        // Nomor dibaca lebih dulu: bila jendela bergeser di tengah pembacaan, bacaan ini dianggap usang.
        let generation = win::layout_gen();
        let g = Self { rect: win::window_rect(h)?, scale: win::scale_for(h), read_at: now, generation };
        st.set_origin(Origin { left: g.rect.left, top: g.rect.top, scale: g.scale });
        Some(g)
    }

    fn stale(&self, now: Instant, dragging: bool) -> bool {
        dragging
            || self.generation != win::layout_gen()
            || now.saturating_duration_since(self.read_at) >= GEO_TTL
    }
}

/// Penerima file dipasang rapat selama tampilan masih membuat jendela anaknya, lalu jarang.
const WARMUP: Duration = Duration::from_secs(30);

fn run(app: AppHandle) {
    let started = Instant::now();
    let mut shown = false;
    let mut fullscreen = false;
    let mut covered = false;
    let mut cx = WIN_W / 2.0;
    let mut sent_cx: Option<f64> = None;
    let mut sent_covered: Option<bool> = None;
    let (mut last_inside, mut last_mascot) = (false, false);
    let mut dwell = Dwell::default();
    let mut handle: Option<HWND> = None;
    let mut geo: Option<Geo> = None;
    let mut memo = win::ForegroundMemo::default();
    let (mut place, mut checks, mut attach, mut topmost) =
        (Every::default(), Every::default(), Every::default(), Every::default());
    let mut seen_epoch = 0;
    let (mut was_dragging, mut was_button) = (false, false);
    let mut cursor: Option<(i32, i32)> = None;
    let mut moved_at = started;
    let mut prev = started;
    let mut period = FAST;

    loop {
        std::thread::sleep(period);
        let now = Instant::now();
        let dt_ms = now.saturating_duration_since(prev).as_millis().min(250) as u32;
        prev = now;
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
        let dragging = st.dragging.load(Ordering::SeqCst);
        let button = win::primary_button_down();
        let pressed = button && !was_button;
        was_button = button;

        // Tampilan yang baru siap, atau dimuat ulang, belum menerima apa pun: kirim keadaan terkini.
        let epoch = st.ready_epoch.load(Ordering::SeqCst);
        if epoch != seen_epoch {
            seen_epoch = epoch;
            (sent_cx, sent_covered) = (None, None);
            (last_inside, last_mascot) = (false, false);
            place.soon();
            checks.soon();
        }
        if was_dragging && !dragging {
            place.soon();
        }
        was_dragging = dragging;

        // Tampilan membuat jendela anaknya belakangan, jadi penerima file dipasang berkala,
        // dan segera setiap kali tombol mouse ditekan: itu awal kemungkinan seretan file.
        let spacing = if pressed || started.elapsed() < WARMUP {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(10)
        };
        if attach.due(now, spacing) {
            let (a, raw) = (app.clone(), h.0 as isize);
            let _ = app.run_on_main_thread(move || dropin::attach(&a, win::hwnd(raw)));
        }

        if !dragging && place.due(now, Duration::from_secs(2)) {
            if let Some(p) = win::place_top(h, WIN_W, WIN_H, st.pos()) {
                cx = p.cx;
                if sent_cx != Some(cx) {
                    let _ = app.emit_to("main", "notch-cx", cx);
                    sent_cx = Some(cx);
                }
            }
        }
        if geo.as_ref().is_none_or(|g| g.stale(now, dragging)) {
            geo = Geo::read(&st, h, now);
        }

        if checks.due(now, Duration::from_millis(250)) {
            if let Some(g) = &geo {
                let f = win::foreground(h, &g.rect, g.scale, cx, st.hide_fullscreen.load(Ordering::SeqCst), &mut memo);
                fullscreen = f.fullscreen;
                if !dragging {
                    covered = f.covered.unwrap_or(covered);
                    if sent_covered != Some(covered) {
                        let _ = app.emit_to("main", "covered", covered);
                        sent_covered = Some(covered);
                    }
                }
            }
        }
        let want_visible = st.ready.load(Ordering::SeqCst)
            && !st.user_hidden.load(Ordering::SeqCst)
            && !fullscreen;

        let reassert = topmost.due(now, Duration::from_secs(2));
        if want_visible != shown || (want_visible && reassert && !win::is_visible(h)) {
            if want_visible {
                win::show_no_activate(h);
                win::keep_topmost(h);
                geo = Geo::read(&st, h, now);
            } else {
                win::hide(h);
            }
            shown = want_visible;
        } else if want_visible && reassert {
            win::keep_topmost(h);
        }

        let tucked = st.tucked.load(Ordering::SeqCst);
        let mut busy = dragging || button;
        let (inside, on_mascot) = if shown {
            match (win::cursor(), geo.as_ref(), st.rect.lock().ok().map(|r| *r)) {
                (Some(at), Some(g), Some(r)) => {
                    if cursor != Some(at) {
                        cursor = Some(at);
                        moved_at = now;
                    }
                    let lx = f64::from(at.0 - g.rect.left) / g.scale;
                    let ly = f64::from(at.1 - g.rect.top) / g.scale;
                    let pad = 3.0;
                    let in_x = lx >= r.x - pad && lx <= r.x + r.w + pad;
                    let inside = if dragging {
                        true
                    } else if tucked && !last_inside {
                        // Jendela yang digeser ke tepi atas (Snap) tidak ikut memunculkan poni.
                        let at_edge = in_x && (-40.0..=3.0).contains(&ly) && !(button && win::moving_window());
                        let ready = dwell.step(at_edge, button, dt_ms);
                        busy |= dwell.counting();
                        ready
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
        period = pace(shown, busy, now.saturating_duration_since(moved_at), eco::active());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: u32 = 25;

    #[test]
    fn muncul_setelah_kursor_ditahan() {
        let mut d = Dwell::default();
        // Pengamatan pertama belum dihitung; setelah itu 14 putaran x 25 ms = 350 ms.
        assert!(!d.step(true, false, STEP));
        for _ in 1..14 {
            assert!(!d.step(true, false, STEP));
        }
        assert!(d.step(true, false, STEP));
    }

    #[test]
    fn jeda_sebelum_tiba_di_tepi_tidak_dihitung() {
        let mut d = Dwell::default();
        // Putaran santai 80 ms: kursor bisa saja baru tiba di ujung jeda pertama,
        // jadi lima pengamatan hanya dihitung 4 x 80 = 320 ms.
        for _ in 0..5 {
            assert!(!d.step(true, false, 80));
        }
        assert!(d.step(true, false, 80));
    }

    #[test]
    fn waktu_nyata_yang_menentukan_bukan_jumlah_putaran() {
        let mut d = Dwell::default();
        assert!(!d.step(true, false, 0));
        // Putaran tertunda karena komputer sibuk: waktu yang berlalu tetap dihitung.
        assert!(!d.step(true, false, 200));
        assert!(d.step(true, false, 200));
    }

    #[test]
    fn mengeklik_tab_tidak_memunculkan_poni() {
        let mut d = Dwell::default();
        assert!(!d.step(true, false, STEP));
        assert!(!d.step(true, true, STEP));
        // Kursor tetap di situ setelah mengeklik: poni tetap menyingkir.
        for _ in 0..100 {
            assert!(!d.step(true, false, STEP));
        }
        // Setelah pergi lalu kembali, bisa dimunculkan lagi.
        d.step(false, false, STEP);
        assert!((0..30).any(|_| d.step(true, false, STEP)));
    }

    #[test]
    fn menyeret_file_ke_atas_memunculkan_poni() {
        let mut d = Dwell::default();
        // Tombol ditekan di bawah, lalu diseret ke tepi atas sambil tetap ditahan.
        assert!(!d.step(false, true, STEP));
        assert!((0..30).any(|_| d.step(true, true, STEP)));
    }

    #[test]
    fn menghitung_hanya_selama_di_tepi() {
        let mut d = Dwell::default();
        assert!(!d.counting());
        d.step(true, false, STEP);
        assert!(d.counting());
        d.step(true, true, STEP);
        assert!(!d.counting(), "setelah mengeklik tidak ada lagi yang dihitung");
        d.step(false, false, STEP);
        assert!(!d.counting());
    }

    #[test]
    fn seretan_menempel_ke_tengah() {
        assert_eq!(dragged(0.5, 5, 1366), 0.5);
        assert_eq!(dragged(0.2, 405, 1366), 0.5);
        assert!(dragged(0.5, -300, 1366) < 0.3);
        assert_eq!(dragged(0.5, 5000, 1366), 1.0);
    }

    #[test]
    fn selang_putaran_mengikuti_keadaan() {
        let long = Duration::from_secs(5);
        let short = Duration::from_millis(100);
        assert_eq!(pace(false, false, long, false), HIDDEN, "poni tidak tampil");
        assert_eq!(pace(true, false, short, false), FAST, "kursor baru saja bergerak");
        assert_eq!(pace(true, true, long, false), FAST, "ada yang ditunggu");
        assert_eq!(pace(true, false, long, false), CALM, "kursor diam");
        assert_eq!(pace(true, false, SETTLE, false), CALM, "tepat di batas diam");
    }

    #[test]
    fn selang_putaran_lebih_jarang_saat_mengalah() {
        let long = Duration::from_secs(5);
        for (shown, busy, still) in [(false, false, long), (true, true, long), (true, false, long), (true, false, Duration::ZERO)] {
            assert!(pace(shown, busy, still, true) > pace(shown, busy, still, false));
        }
    }

    #[test]
    fn pekerjaan_berkala_menurut_jam() {
        let t0 = Instant::now();
        let mut e = Every::default();
        assert!(e.due(t0, Duration::from_secs(2)), "pertama kali langsung");
        assert!(!e.due(t0 + Duration::from_millis(1900), Duration::from_secs(2)));
        assert!(e.due(t0 + Duration::from_secs(2), Duration::from_secs(2)));
        assert!(!e.due(t0 + Duration::from_millis(2100), Duration::from_secs(2)));
        e.soon();
        assert!(e.due(t0 + Duration::from_millis(2200), Duration::from_secs(2)), "diminta lebih cepat");
    }

    #[test]
    fn bacaan_letak_jendela_kedaluwarsa() {
        let t0 = Instant::now();
        let g = Geo { rect: RECT::default(), scale: 1.0, read_at: t0, generation: win::layout_gen() };
        assert!(!g.stale(t0 + Duration::from_millis(100), false));
        assert!(g.stale(t0 + GEO_TTL, false), "terlalu lama");
        assert!(g.stale(t0, true), "selama poni diseret selalu dibaca ulang");
    }
}
