//! Pembantu Win32: posisi jendela, DPI, kursor, dan deteksi layar penuh.
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, IsIconic,
    SM_SWAPBUTTON, GetGUIThreadInfo, GUITHREADINFO, GUI_INMOVESIZE,
    GetWindowThreadProcessId, IsWindowVisible, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE,
    SW_SHOWNOACTIVATE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, IsWindow,
    SetForegroundWindow, SetLayeredWindowAttributes, LWA_ALPHA, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};
use windows::Win32::Foundation::COLORREF;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::time::{Duration, Instant};

static PREV_FOREGROUND: AtomicIsize = AtomicIsize::new(0);
/// Bertambah setiap kali jendela poni benar-benar digeser atau diubah ukurannya,
/// agar pihak yang menyimpan letak jendela tahu kapan harus membacanya lagi.
static LAYOUT_GEN: AtomicU64 = AtomicU64::new(0);

pub fn layout_gen() -> u64 {
    LAYOUT_GEN.load(Ordering::Relaxed)
}

pub fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut core::ffi::c_void)
}

pub fn cursor() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p).ok()? };
    Some((p.x, p.y))
}

pub fn window_rect(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r).ok()? };
    Some(r)
}

fn monitor_info(m: HMONITOR) -> Option<MONITORINFO> {
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let ok: BOOL = unsafe { GetMonitorInfoW(m, &mut mi) };
    ok.as_bool().then_some(mi)
}

fn monitor_scale(m: HMONITOR) -> f64 {
    let (mut x, mut y) = (0u32, 0u32);
    if unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y) }.is_ok() && x > 0 {
        x as f64 / 96.0
    } else {
        1.0
    }
}

/// Skala DPI monitor tempat jendela berada.
pub fn scale_for(h: HWND) -> f64 {
    let m = unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) };
    monitor_scale(m)
}

/// Jarak terdekat pusat poni dari tepi layar (satuan logis), supaya poni kecil tetap utuh.
const EDGE: f64 = 110.0;
/// Setengah lebar poni kecil dan kedalaman yang ditutupinya (satuan logis).
const PILL_HALF: f64 = 100.0;
const PILL_DEPTH: f64 = 24.0;

fn primary() -> Option<(RECT, f64)> {
    let m = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    Some((monitor_info(m)?.rcMonitor, monitor_scale(m)))
}

/// Letak kiri jendela dan pusat poni (piksel). Jendela tidak keluar layar,
/// poni digambar bergeser di dalamnya.
fn layout(left: i32, width: i32, win_w: i32, pos: f64, scale: f64) -> (i32, i32) {
    let edge = ((EDGE * scale).round() as i32).min(width / 2);
    let center = left + (pos.clamp(0.0, 1.0) * f64::from(width)).round() as i32;
    let center = center.clamp(left + edge, left + width - edge);
    let x = if win_w >= width {
        left + (width - win_w) / 2
    } else {
        (center - win_w / 2).clamp(left, left + width - win_w)
    };
    (x, center)
}

/// Hasil penempatan jendela.
pub struct Placement {
    /// Pusat poni di dalam jendela (satuan logis).
    pub cx: f64,
    /// Posisi yang benar-benar dipakai, 0 paling kiri sampai 1 paling kanan.
    pub pos: f64,
}

/// Letakkan jendela di tepi atas monitor utama dengan pusat poni di `pos` lebar layar.
pub fn place_top(h: HWND, logical_w: f64, logical_h: f64, pos: f64) -> Option<Placement> {
    let (rc, s) = primary()?;
    let width = (rc.right - rc.left).max(1);
    let pw = (logical_w * s).round() as i32;
    let ph = (logical_h * s).round() as i32;
    let (x, center) = layout(rc.left, width, pw, pos, s);
    let y = rc.top;
    let moved = window_rect(h)
        .is_none_or(|c| c.left != x || c.top != y || c.right - c.left != pw || c.bottom - c.top != ph);
    if moved {
        unsafe {
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, pw, ph, SWP_NOACTIVATE);
        }
        LAYOUT_GEN.fetch_add(1, Ordering::Relaxed);
    }
    Some(Placement { cx: f64::from(center - x) / s, pos: f64::from(center - rc.left) / f64::from(width) })
}

/// Lebar monitor utama dalam piksel.
pub fn primary_width() -> Option<i32> {
    primary().map(|(r, _)| r.right - r.left)
}

/// Tombol utama mouse sedang ditekan (mengikuti pengaturan kidal).
pub fn primary_button_down() -> bool {
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let key = if swapped { VK_RBUTTON } else { VK_LBUTTON };
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

/// Sedang ada jendela yang digeser atau diubah ukurannya.
pub fn moving_window() -> bool {
    let mut info = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    unsafe { GetGUIThreadInfo(0, &mut info) }.is_ok() && info.flags.contains(GUI_INMOVESIZE)
}

/// Jendela dianggap berada di bawah poni bila bagian atasnya (judul atau tab) tertutup.
fn covers(w: &RECT, left: i32, right: i32, y: i32) -> bool {
    w.top < y && w.bottom > y && w.left < right && w.right > left
}

/// Jenis jendela aktif menurut nama kelas dan pemiliknya.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// Desktop: tidak menghalangi poni.
    Desktop,
    /// Taskbar: bukan jendela aplikasi, jadi tidak dinilai.
    Taskbar,
    /// Lapisan sistem (Alt+Tab, Task View): tidak dinilai menutupi poni, tetapi bisa memenuhi layar.
    Overlay,
    /// Jendela Cilukba sendiri, misalnya Pengaturan: tidak membuat poni menyingkir.
    Own,
    /// Jendela aplikasi lain.
    App,
}

fn classify(class: &str, own: bool) -> Kind {
    match class {
        "Progman" | "WorkerW" => Kind::Desktop,
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" => Kind::Taskbar,
        "MultitaskingViewFrame" | "XamlExplorerHostIslandWindow" | "ForegroundStaging" => Kind::Overlay,
        _ if own => Kind::Own,
        _ => Kind::App,
    }
}

/// Nama kelas dan pemilik sebuah jendela tidak berubah selama jendelanya ada, jadi cukup
/// ditanyakan sekali per jendela aktif. Batas waktunya menjaga bila nomor jendela dipakai ulang.
#[derive(Default)]
pub struct ForegroundMemo {
    hwnd: isize,
    kind: Option<(Kind, Instant)>,
}

const MEMO_TTL: Duration = Duration::from_secs(3);

impl ForegroundMemo {
    fn kind_of(&mut self, fg: HWND) -> Kind {
        let raw = fg.0 as isize;
        if let (true, Some((kind, at))) = (self.hwnd == raw, self.kind) {
            if at.elapsed() < MEMO_TTL {
                return kind;
            }
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(fg, Some(&mut pid)) };
        let kind = classify(&class_name(fg), pid == unsafe { GetCurrentProcessId() });
        self.hwnd = raw;
        self.kind = Some((kind, Instant::now()));
        kind
    }
}

/// Keadaan jendela aktif terhadap poni.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Foreground {
    /// Bagian atas jendela aktif (judul atau deretan tab) berada tepat di bawah poni.
    /// `None` bila tidak bisa dinilai (yang aktif poni sendiri, taskbar, atau Alt+Tab).
    pub covered: Option<bool>,
    /// Jendela aktif memenuhi seluruh monitor tempat poni berada.
    pub fullscreen: bool,
}

/// Dinilai sekaligus dari satu pembacaan jendela aktif. `mine` dan `scale` adalah letak jendela
/// poni dan skala monitornya, `notch_cx` pusat poni di dalam jendela (satuan logis).
pub fn foreground(
    ours: HWND,
    mine: &RECT,
    scale: f64,
    notch_cx: f64,
    check_fullscreen: bool,
    memo: &mut ForegroundMemo,
) -> Foreground {
    let unknown = Foreground { covered: None, fullscreen: false };
    let fg = unsafe { GetForegroundWindow() };
    if fg.is_invalid() || fg == ours {
        return unknown;
    }
    let kind = memo.kind_of(fg);
    match kind {
        Kind::Desktop | Kind::Own => return Foreground { covered: Some(false), fullscreen: false },
        Kind::Taskbar => return unknown,
        Kind::Overlay | Kind::App => {}
    }
    let iconic = kind == Kind::App && unsafe { IsIconic(fg) }.as_bool();
    let rect = if iconic { None } else { window_rect(fg) };
    let covered = match kind {
        Kind::App if iconic => Some(false),
        Kind::App => rect.map(|other| {
            let x = mine.left + (notch_cx * scale) as i32;
            let half = (PILL_HALF * scale) as i32;
            covers(&other, x - half, x + half, mine.top + (PILL_DEPTH * scale) as i32)
        }),
        _ => None,
    };
    let fullscreen = check_fullscreen && rect.is_some_and(|r| fills_monitor_of(fg, ours, &r));
    Foreground { covered, fullscreen }
}

/// Jendela `fg` berada di monitor yang sama dengan `ours` dan menutupinya penuh.
fn fills_monitor_of(fg: HWND, ours: HWND, r: &RECT) -> bool {
    let mon = unsafe { MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) };
    if mon != unsafe { MonitorFromWindow(ours, MONITOR_DEFAULTTONEAREST) } {
        return false;
    }
    monitor_info(mon).is_some_and(|mi| fills(r, &mi.rcMonitor))
}

fn fills(r: &RECT, m: &RECT) -> bool {
    r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
}

pub fn keep_topmost(h: HWND) {
    unsafe {
        let _ = SetWindowPos(
            h,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Pastikan gaya jendela poni benar: tool window (tidak di taskbar/Alt+Tab), tidak merebut
/// fokus saat diklik, selalu "layered" agar tetap tergambar, dan tembus klik bila `click_through`.
/// Dipanggil berulang karena Tauri kadang menulis ulang gaya jendela.
pub fn enforce_style(h: HWND, click_through: bool) {
    unsafe {
        let cur = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let mut want = (cur
            | WS_EX_TOOLWINDOW.0 as isize
            | WS_EX_NOACTIVATE.0 as isize
            | WS_EX_LAYERED.0 as isize)
            & !(WS_EX_APPWINDOW.0 as isize);
        if click_through {
            want |= WS_EX_TRANSPARENT.0 as isize;
        } else {
            want &= !(WS_EX_TRANSPARENT.0 as isize);
        }
        if want != cur {
            let had_layered = cur & WS_EX_LAYERED.0 as isize != 0;
            SetWindowLongPtrW(h, GWL_EXSTYLE, want);
            if !had_layered {
                let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
            }
        }
    }
}

pub fn show_no_activate(h: HWND) {
    unsafe {
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
    }
}

pub fn hide(h: HWND) {
    unsafe {
        let _ = ShowWindow(h, SW_HIDE);
    }
}

pub fn is_visible(h: HWND) -> bool {
    unsafe { IsWindowVisible(h).as_bool() }
}

fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

/// Ingat jendela yang sedang aktif lalu jadikan poni aktif (untuk mengetik).
pub fn take_focus(ours: HWND) {
    let fg = unsafe { GetForegroundWindow() };
    if !fg.is_invalid() && fg != ours {
        PREV_FOREGROUND.store(fg.0 as isize, Ordering::SeqCst);
    }
    unsafe {
        let _ = SetForegroundWindow(ours);
    }
}

/// Kembalikan fokus ke jendela sebelumnya bila poni sedang aktif.
pub fn release_focus(ours: HWND) {
    let fg = unsafe { GetForegroundWindow() };
    if fg != ours {
        return;
    }
    let prev = hwnd(PREV_FOREGROUND.swap(0, Ordering::SeqCst));
    if !prev.is_invalid() && unsafe { IsWindow(Some(prev)).as_bool() } {
        unsafe {
            let _ = SetForegroundWindow(prev);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jendela_tetap_di_dalam_layar() {
        // Layar 1366 piksel, jendela poni 760.
        assert_eq!(layout(0, 1366, 760, 0.5, 1.0), (303, 683));
        assert_eq!(layout(0, 1366, 760, 0.0, 1.0), (0, 110));
        assert_eq!(layout(0, 1366, 760, 1.0, 1.0), (606, 1256));
        // Layar kedua di sebelah kiri dengan skala 150%.
        assert_eq!(layout(-1920, 1920, 1140, 0.0, 1.5), (-1920, -1755));
    }

    #[test]
    fn jenis_jendela_aktif() {
        assert_eq!(classify("Progman", false), Kind::Desktop);
        assert_eq!(classify("WorkerW", false), Kind::Desktop);
        assert_eq!(classify("Shell_TrayWnd", false), Kind::Taskbar);
        assert_eq!(classify("Shell_SecondaryTrayWnd", false), Kind::Taskbar);
        assert_eq!(classify("XamlExplorerHostIslandWindow", false), Kind::Overlay);
        assert_eq!(classify("MultitaskingViewFrame", false), Kind::Overlay);
        assert_eq!(classify("Chrome_WidgetWin_1", false), Kind::App);
        assert_eq!(classify("Chrome_WidgetWin_1", true), Kind::Own);
    }

    #[test]
    fn layar_penuh_hanya_bila_menutup_seluruh_monitor() {
        let rect = |left, top, right, bottom| RECT { left, top, right, bottom };
        let monitor = rect(0, 0, 1366, 768);
        assert!(fills(&rect(0, 0, 1366, 768), &monitor), "video layar penuh");
        assert!(fills(&rect(-8, -8, 1374, 776), &monitor), "melebihi tepi");
        assert!(!fills(&rect(-8, -8, 1374, 728), &monitor), "dimaksimalkan, taskbar masih terlihat");
        assert!(!fills(&rect(100, 100, 900, 600), &monitor), "jendela biasa");
    }

    #[test]
    fn tab_browser_dianggap_di_bawah_poni() {
        let rect = |left, top, right, bottom| RECT { left, top, right, bottom };
        let (l, r, y) = (583, 783, 24);
        assert!(covers(&rect(-8, -8, 1374, 736), l, r, y), "jendela dimaksimalkan");
        assert!(covers(&rect(0, 0, 683, 728), l, r, y), "menempel di separuh kiri");
        assert!(!covers(&rect(0, 0, 500, 728), l, r, y), "tidak sampai ke bawah poni");
        assert!(!covers(&rect(200, 120, 1100, 700), l, r, y), "jendela biasa di tengah layar");
    }
}
