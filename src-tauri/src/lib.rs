mod aicli;
mod audio;
mod autostart;
mod brightness;
mod clip;
mod controls;
mod downloads;
mod dragout;
mod dropin;
mod eco;
mod hover;
mod launcher;
mod media;
mod net;
mod netwatch;
mod notifications;
mod ocr;
mod osd;
mod procs;
mod recorder;
mod secret;
mod share;
mod storage;
mod sysinfo;
mod transcribe;
mod update;
mod win;

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const CTRL_ALT: Modifiers = Modifiers::CONTROL.union(Modifiers::ALT);
const CTRL_SHIFT: Modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);

/// Pintasan utama dan cadangannya. Bila kombinasi pertama sudah dipakai
/// aplikasi lain, Cilukba memakai kombinasi berikutnya yang masih bebas.
const ASK_KEYS: [(Modifiers, Code, &str); 3] = [
    (CTRL_ALT, Code::Space, "Ctrl + Alt + Spasi"),
    (CTRL_ALT, Code::KeyA, "Ctrl + Alt + A"),
    (CTRL_ALT, Code::KeyK, "Ctrl + Alt + K"),
];
const OCR_KEYS: [(Modifiers, Code, &str); 3] = [
    (CTRL_ALT, Code::KeyO, "Ctrl + Alt + O"),
    (CTRL_SHIFT, Code::KeyO, "Ctrl + Shift + O"),
    (CTRL_ALT, Code::KeyP, "Ctrl + Alt + P"),
];
const TRANSLATE_KEYS: [(Modifiers, Code, &str); 3] = [
    (CTRL_ALT, Code::KeyT, "Ctrl + Alt + T"),
    (CTRL_ALT, Code::KeyY, "Ctrl + Alt + Y"),
    (CTRL_ALT, Code::KeyL, "Ctrl + Alt + L"),
];

const MIC_KEYS: [(Modifiers, Code, &str); 3] = [
    (CTRL_ALT, Code::KeyM, "Ctrl + Alt + M"),
    (CTRL_SHIFT, Code::KeyM, "Ctrl + Shift + M"),
    (CTRL_ALT, Code::KeyU, "Ctrl + Alt + U"),
];
const REC_KEYS: [(Modifiers, Code, &str); 3] = [
    (CTRL_ALT, Code::KeyR, "Ctrl + Alt + R"),
    (CTRL_ALT, Code::KeyE, "Ctrl + Alt + E"),
    (CTRL_ALT, Code::KeyW, "Ctrl + Alt + W"),
];

static ASK_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
// Panah kiri/kanan untuk pindah halaman; hanya terdaftar selama poni terbuka tanpa fokus ketik.
static NAV_PREV_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static NAV_NEXT_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static OCR_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static TRANSLATE_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static MIC_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static REC_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[derive(Default)]
struct HotkeyStatus(std::sync::Mutex<Vec<HotkeyInfo>>);

#[derive(Serialize, Clone)]
struct HotkeyInfo {
    action: &'static str,
    keys: String,
    ok: bool,
}

#[tauri::command]
fn hotkey_status(state: tauri::State<HotkeyStatus>) -> Vec<HotkeyInfo> {
    state
        .0
        .lock()
        .map(|v| v.clone())
        .unwrap_or_default()
}

fn open_settings_window(app: &AppHandle, section: Option<String>) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(s) = section {
            let _ = app.emit_to("settings", "settings-section", s);
        }
        return;
    }
    let url = match section {
        Some(s) => format!("settings.html#{s}"),
        None => "settings.html".into(),
    };
    let _ = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App(url.into()))
        .title("Pengaturan Cilukba")
        .inner_size(880.0, 620.0)
        .min_inner_size(760.0, 520.0)
        .center()
        .visible(false)
        .build();
}

#[tauri::command]
async fn open_settings(app: AppHandle, section: Option<String>) {
    open_settings_window(&app, section);
}

#[tauri::command]
fn show_window(window: tauri::WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

fn main_hwnd(app: &AppHandle) -> Option<windows::Win32::Foundation::HWND> {
    let w = app.get_webview_window("main")?;
    let raw = w.hwnd().ok()?;
    Some(win::hwnd(raw.0 as isize))
}

#[tauri::command]
fn focus_notch(app: AppHandle) {
    if let Some(h) = main_hwnd(&app) {
        win::take_focus(h);
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn release_focus(app: AppHandle) {
    if let Some(h) = main_hwnd(&app) {
        win::release_focus(h);
    }
}

#[derive(Serialize)]
struct Battery {
    percent: Option<u8>,
    charging: bool,
}

/// Status baterai untuk cincin kecil di kepala poni. percent kosong bila tidak ada baterai.
#[tauri::command]
fn battery() -> Battery {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_err() {
        return Battery { percent: None, charging: false };
    }
    // 128 = tidak ada baterai, 255 = tidak diketahui.
    let none = s.BatteryFlag & 128 != 0 || s.BatteryFlag == 255 || s.BatteryLifePercent > 100;
    Battery {
        percent: if none { None } else { Some(s.BatteryLifePercent) },
        charging: s.ACLineStatus == 1,
    }
}

#[derive(Serialize)]
struct CursorPos {
    x: f64,
    y: f64,
}

/// Posisi kursor relatif terhadap jendela poni (satuan logis), untuk mata yang melirik.
#[tauri::command]
fn cursor_pos(app: AppHandle) -> Option<CursorPos> {
    // Letak jendela diambil dari pemantau kursor: bertanya ke Tauri harus menunggu utas jendela.
    let o = app.state::<hover::HoverState>().origin()?;
    let (cx, cy) = win::cursor()?;
    Some(CursorPos { x: f64::from(cx - o.left) / o.scale, y: f64::from(cy - o.top) / o.scale })
}

/// Simpan foto dari Cermin ke folder Gambar\Cilukba, lalu kembalikan lokasinya.
#[tauri::command]
fn save_photo(app: AppHandle, png_base64: String) -> Result<String, String> {
    use base64::Engine;
    use windows::Win32::System::SystemInformation::GetLocalTime;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(png_base64.trim())
        .map_err(|_| "Foto rusak".to_string())?;
    let dir = app
        .path()
        .picture_dir()
        .map_err(|_| "Folder Gambar tidak ditemukan".to_string())?
        .join("Cilukba");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let t = unsafe { GetLocalTime() };
    let name = format!(
        "Cermin {:04}-{:02}-{:02} {:02}.{:02}.{:02}.png",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    );
    let path = dir.join(name);
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

/// Peragaan animasi otomatis, hanya untuk versi pengembangan (CILUKBA_DEMO=1).
#[tauri::command]
fn demo_mode() -> bool {
    cfg!(debug_assertions) && std::env::var("CILUKBA_DEMO").is_ok()
}

#[tauri::command]
fn get_autostart() -> bool {
    autostart::is_enabled()
}

#[tauri::command]
fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> {
    if on {
        autostart::enable()?;
    } else {
        autostart::disable()?;
    }
    // Pilihan pengguna diingat, supaya bisa dipulihkan setelah dipasang ulang.
    storage::save_json(app, "autostart".into(), serde_json::json!({ "on": on }))
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    // Selain alamat web, hanya halaman Pengaturan Windows berikut yang boleh dibuka.
    const PAGES: [&str; 7] = [
        "ms-settings:privacy-webcam",
        "ms-settings:privacy-microphone",
        "ms-settings:privacy-notifications",
        "ms-settings:sound",
        "ms-settings:display",
        "ms-settings:network-wifi",
        "ms-settings:bluetooth",
    ];
    let settings_page = PAGES.contains(&url.as_str());
    if !(url.starts_with("https://") || url.starts_with("http://") || settings_page) {
        return Err("alamat tidak valid".into());
    }
    open_with_shell(&url)
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    if !std::path::Path::new(&path).exists() {
        return Err("NOT_FOUND".into());
    }
    open_with_shell(&path)
}

#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    if !std::path::Path::new(&path).exists() {
        return Err("NOT_FOUND".into());
    }
    std::process::Command::new("explorer.exe")
        .arg(format!("/select,{path}"))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn path_exists(paths: Vec<String>) -> Vec<bool> {
    paths.iter().map(|p| std::path::Path::new(p).exists()).collect()
}

fn open_with_shell(target: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", target])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_notch_hidden(app: AppHandle, hidden: bool) {
    app.state::<hover::HoverState>().user_hidden.store(hidden, Ordering::SeqCst);
    if let Some(item) = app.try_state::<TrayToggle>() {
        let _ = item.0.set_checked(hidden);
    }
}

#[tauri::command]
fn log_js(message: String) {
    eprintln!("[cilukba:js] {message}");
}

fn shut_down(app: &AppHandle) {
    // Rekaman yang sedang berjalan disimpan dulu.
    recorder::stop(app);
    app.exit(0);
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    shut_down(&app);
}

struct TrayToggle(CheckMenuItem<tauri::Wry>);

/// Selama poni terbuka, panah kiri/kanan memindah halaman meski jendela poni tidak difokus.
/// Dilepas lagi begitu poni tertutup atau kotak ketik di poni aktif, supaya aplikasi lain tidak terganggu.
#[tauri::command]
fn set_nav_keys(app: AppHandle, on: bool) {
    let gs = app.global_shortcut();
    for (code, slot) in [(Code::ArrowLeft, &NAV_PREV_ID), (Code::ArrowRight, &NAV_NEXT_ID)] {
        let sc = Shortcut::new(None, code);
        if on {
            if !gs.is_registered(sc) && gs.register(sc).is_ok() {
                slot.store(sc.id(), Ordering::SeqCst);
            }
        } else if gs.is_registered(sc) {
            let _ = gs.unregister(sc);
            slot.store(0, Ordering::SeqCst);
        }
    }
}

fn register_hotkeys(app: &AppHandle) {
    let gs = app.global_shortcut();
    let mut status = Vec::new();
    for (action, list, slot) in [
        ("ask", &ASK_KEYS, &ASK_ID),
        ("ocr", &OCR_KEYS, &OCR_ID),
        ("translate", &TRANSLATE_KEYS, &TRANSLATE_ID),
        ("mic", &MIC_KEYS, &MIC_ID),
        ("record", &REC_KEYS, &REC_ID),
    ] {
        let mut info = HotkeyInfo { action, keys: list[0].2.to_string(), ok: false };
        for (m, c, label) in list.iter() {
            let sc = Shortcut::new(Some(*m), *c);
            if gs.register(sc).is_ok() {
                slot.store(sc.id(), Ordering::SeqCst);
                info = HotkeyInfo { action, keys: label.to_string(), ok: true };
                break;
            }
        }
        status.push(info);
    }
    if let Ok(mut s) = app.state::<HotkeyStatus>().0.lock() {
        *s = status;
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Pengaturan Cilukba", true, None::<&str>)?;
    let hide = CheckMenuItem::with_id(app, "hide", "Sembunyikan poni", true, false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &hide, &PredefinedMenuItem::separator(app)?, &quit])?;
    app.manage(TrayToggle(hide.clone()));

    let mut tray = TrayIconBuilder::with_id("cilukba")
        .tooltip("Cilukba")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "settings" => open_settings_window(app, None),
            "hide" => {
                let st = app.state::<hover::HoverState>();
                let now = !st.user_hidden.load(Ordering::SeqCst);
                st.user_hidden.store(now, Ordering::SeqCst);
                if let Some(t) = app.try_state::<TrayToggle>() {
                    let _ = t.0.set_checked(now);
                }
            }
            "quit" => shut_down(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                open_settings_window(tray.app_handle(), None);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            open_settings_window(app, None);
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let id = shortcut.id();
                    if id == NAV_PREV_ID.load(Ordering::SeqCst) {
                        let _ = app.emit_to("main", "hotkey", "prev");
                    } else if id == NAV_NEXT_ID.load(Ordering::SeqCst) {
                        let _ = app.emit_to("main", "hotkey", "next");
                    } else if id == ASK_ID.load(Ordering::SeqCst) {
                        focus_notch(app.clone());
                        let _ = app.emit_to("main", "hotkey", "ask");
                    } else if id == OCR_ID.load(Ordering::SeqCst) {
                        let _ = app.emit_to("main", "hotkey", "ocr");
                    } else if id == TRANSLATE_ID.load(Ordering::SeqCst) {
                        let _ = app.emit_to("main", "hotkey", "translate");
                    } else if id == MIC_ID.load(Ordering::SeqCst) {
                        // Indikator di poni muncul sendiri lewat pemantau mikrofon.
                        std::thread::spawn(|| {
                            let _ = controls::toggle_mic_now();
                        });
                    } else if id == REC_ID.load(Ordering::SeqCst) {
                        let _ = app.emit_to("main", "hotkey", "record");
                    }
                })
                .build(),
        )
        // Cermin memakai kamera; izinkan hanya untuk jendela poni, tanpa kotak dialog.
        .on_permission_request(|webview, kind| {
            use tauri::webview::{PermissionKind, PermissionResponse};
            if webview.label() == "main" && matches!(kind, PermissionKind::Camera) {
                PermissionResponse::Allow
            } else {
                PermissionResponse::Default
            }
        })
        .manage(hover::HoverState::default())
        .manage(aicli::AiCliState::default())
        .manage(clip::ClipState::default())
        .manage(media::MediaCtl::default())
        .manage(HotkeyStatus::default())
        .manage(recorder::RecorderState::default())
        .invoke_handler(tauri::generate_handler![
            hover::set_hit_rect,
            hover::set_mascot_rect,
            hover::set_notch_position,
            hover::drag_notch,
            aicli::ai_cli_status,
            aicli::ai_cli_ask,
            aicli::ai_cli_cancel,
            aicli::ai_cli_login,
            set_nav_keys,
            hover::notch_ready,
            hover::set_hide_fullscreen,
            eco::set_auto_eco,
            eco::eco_state,
            media::media_cmd,
            media::media_state,
            net::fetch_text,
            net::gemini_generate,
            net::gemini_models,
            secret::api_key_status,
            secret::set_api_key,
            storage::load_json,
            storage::save_json,
            clip::clip_history,
            clip::clip_clear,
            clip::clip_remove,
            clip::clip_set_enabled,
            clip::copy_text,
            clip::read_clipboard,
            ocr::ocr_capture,
            ocr::ocr_cancel,
            open_settings,
            show_window,
            focus_notch,
            release_focus,
            demo_mode,
            battery,
            cursor_pos,
            save_photo,
            sysinfo::sys_stats,
            get_autostart,
            set_autostart,
            open_url,
            open_path,
            reveal_path,
            path_exists,
            set_notch_hidden,
            hotkey_status,
            log_js,
            quit_app,
            controls::controls_state,
            controls::set_volume,
            controls::set_speaker_mute,
            controls::set_mic_muted,
            controls::toggle_mic,
            controls::set_brightness,
            controls::set_keep_awake,
            controls::set_radio,
            controls::lock_screen,
            controls::take_screenshot,
            notifications::set_notifications,
            notifications::notification_access,
            notifications::open_app,
            downloads::set_download_alerts,
            dragout::drag_file_out,
            recorder::rec_start,
            recorder::rec_stop,
            recorder::rec_pause,
            recorder::rec_status,
            recorder::rec_list,
            recorder::rec_text,
            recorder::rec_summary,
            recorder::rec_save_summary,
            recorder::rec_folder,
            update::update_check,
            update::update_install,
            netwatch::set_net_watch,
            launcher::list_apps,
            launcher::shortcut_icon,
            launcher::launch_shortcut,
            share::share_start,
            share::share_stop,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            // Pengaturan awal dari file agar perilaku sudah benar sebelum tampilan dimuat.
            let settings = storage::read(&handle, "settings");
            let flag = |k: &str, d: bool| {
                settings.as_ref().and_then(|s| s.get(k)).and_then(|v| v.as_bool()).unwrap_or(d)
            };
            app.state::<hover::HoverState>()
                .hide_fullscreen
                .store(flag("hideFullscreen", true), Ordering::SeqCst);
            eco::set_auto_flag(flag("autoEco", true));
            app.state::<clip::ClipState>()
                .enabled
                .store(flag("clipboardHistory", true), Ordering::SeqCst);
            notifications::ENABLED.store(flag("winNotifications", true), Ordering::SeqCst);
            downloads::ENABLED.store(flag("downloadAlerts", true), Ordering::SeqCst);
            netwatch::ENABLED.store(flag("netAlerts", true), Ordering::SeqCst);
            if let Some(pos) = settings.as_ref().and_then(|s| s.get("notchPos")).and_then(|v| v.as_f64()) {
                app.state::<hover::HoverState>().set_pos(pos);
            }

            // Jalankan bersama Windows: aktif sejak pertama dipakai, kecuali pengguna mematikannya.
            // Entri dipulihkan bila hilang (misalnya setelah dipasang ulang) atau menunjuk lokasi lama.
            // Versi pengembangan tidak didaftarkan agar tidak tertinggal di registri.
            if !cfg!(debug_assertions) {
                let pref = storage::read(&handle, "autostart").and_then(|v| v.get("on").and_then(|b| b.as_bool()));
                match pref {
                    Some(false) => {}
                    Some(true) => autostart::ensure(),
                    None => {
                        autostart::ensure();
                        let _ = storage::save_json(handle.clone(), "autostart".into(), serde_json::json!({ "on": true }));
                    }
                }
            }

            if let Some(w) = app.get_webview_window("main") {
                if let Ok(raw) = w.hwnd() {
                    let h = win::hwnd(raw.0 as isize);
                    win::enforce_style(h, true);
                    win::place_top(h, hover::WIN_W, hover::WIN_H, app.state::<hover::HoverState>().pos());
                }
            }

            build_tray(&handle)?;
            register_hotkeys(&handle);
            hover::start(handle.clone());
            eco::start(handle.clone());
            media::start(handle.clone());
            osd::start(handle.clone());
            notifications::start(handle.clone());
            downloads::start(handle.clone());
            netwatch::start(handle.clone());
            clip::start(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Cilukba");
}
