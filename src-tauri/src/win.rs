//! Pembantu Win32: posisi jendela, DPI, kursor, dan deteksi layar penuh.
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsWindowVisible, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE,
    SW_SHOWNOACTIVATE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, IsWindow,
    SetForegroundWindow, SetLayeredWindowAttributes, LWA_ALPHA, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};
use windows::Win32::Foundation::COLORREF;
use std::sync::atomic::{AtomicIsize, Ordering};

static PREV_FOREGROUND: AtomicIsize = AtomicIsize::new(0);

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

/// Letakkan jendela di tengah atas monitor utama. Mengembalikan true jika dipindah.
pub fn place_top_center(h: HWND, logical_w: f64, logical_h: f64) -> bool {
    let m = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    let Some(mi) = monitor_info(m) else { return false };
    let s = monitor_scale(m);
    let rc = mi.rcMonitor;
    let pw = (logical_w * s).round() as i32;
    let ph = (logical_h * s).round() as i32;
    let x = rc.left + ((rc.right - rc.left) - pw) / 2;
    let y = rc.top;
    if let Some(cur) = window_rect(h) {
        if cur.left == x && cur.top == y && cur.right - cur.left == pw && cur.bottom - cur.top == ph {
            return false;
        }
    }
    unsafe {
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, pw, ph, SWP_NOACTIVATE);
    }
    true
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

/// True jika jendela aktif (milik aplikasi lain) menutupi penuh monitor tempat poni berada.
pub fn foreground_fullscreen(ours: HWND) -> bool {
    let fg = unsafe { GetForegroundWindow() };
    if fg.is_invalid() || fg == ours {
        return false;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(fg, Some(&mut pid)) };
    if pid == unsafe { GetCurrentProcessId() } {
        return false;
    }
    let cls = class_name(fg);
    if matches!(
        cls.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    ) {
        return false;
    }
    let mon_fg = unsafe { MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) };
    let mon_ours = unsafe { MonitorFromWindow(ours, MONITOR_DEFAULTTONEAREST) };
    if mon_fg != mon_ours {
        return false;
    }
    let (Some(r), Some(mi)) = (window_rect(fg), monitor_info(mon_fg)) else {
        return false;
    };
    let m = mi.rcMonitor;
    r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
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
