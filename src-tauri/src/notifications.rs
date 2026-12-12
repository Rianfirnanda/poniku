//! Notifikasi Windows (WhatsApp, email, dan lainnya) diteruskan ke poni.
//! Aplikasi desktop tidak mendapat kabar langsung dari Windows, jadi daftar
//! notifikasi diperiksa berkala dan yang baru dikirim ke tampilan.
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows::core::HSTRING;
use windows::ApplicationModel::AppInfo;
use windows::Foundation::Size;
use windows::Storage::Streams::DataReader;
use windows::UI::Notifications::Management::{
    UserNotificationListener, UserNotificationListenerAccessStatus,
};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY};

use crate::audio;

pub static ENABLED: AtomicBool = AtomicBool::new(true);

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WinNotification {
    pub id: u32,
    pub app: String,
    pub app_id: String,
    pub title: String,
    pub body: String,
    pub icon: Option<String>,
}

fn logo(info: &AppInfo) -> windows::core::Result<String> {
    let source = info.DisplayInfo()?.GetLogo(Size { Width: 48.0, Height: 48.0 })?;
    let stream = source.OpenReadAsync()?.get()?;
    let size = stream.Size()?;
    if size == 0 || size > 512 * 1024 {
        return Err(windows::core::Error::from_hresult(windows::core::HRESULT(-1)));
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size as u32)?.get()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes)?;
    let kind = stream.ContentType()?.to_string();
    let kind = if kind.starts_with("image/") { kind } else { "image/png".into() };
    Ok(format!("data:{kind};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Aplikasi desktop (Chrome dan lainnya) tidak memberi logo lewat notifikasinya,
/// jadi ikonnya diambil dari daftar aplikasi di menu Start.
fn shell_icon(app_id: &str) -> Option<String> {
    if !valid_app_id(app_id) {
        return None;
    }
    item_icon(&format!("shell:AppsFolder\\{app_id}"))
}

/// Ikon apa pun yang dikenal Windows (aplikasi, file, folder) sebagai gambar PNG.
pub(crate) fn item_icon(parsing_name: &str) -> Option<String> {
    unsafe {
        let name = HSTRING::from(parsing_name);
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&name, None).ok()?;
        let bitmap = item.GetImage(SIZE { cx: 48, cy: 48 }, SIIGBF_ICONONLY).ok()?;
        let image = pixels(bitmap);
        let _ = DeleteObject(bitmap.into());
        let (w, h, rgba) = image?;
        png_url(w, h, &rgba)
    }
}

/// Isi bitmap Windows sebagai RGBA.
unsafe fn pixels(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = BITMAP::default();
    let size = std::mem::size_of::<BITMAP>() as i32;
    if GetObjectW(bitmap.into(), size, Some(&mut info as *mut BITMAP as *mut _)) == 0 {
        return None;
    }
    let (w, h) = (info.bmWidth, info.bmHeight.abs());
    if !(1..=256).contains(&w) || !(1..=256).contains(&h) {
        return None;
    }
    let mut header = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // urutan baris dari atas
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut data = vec![0u8; (w * h * 4) as usize];
    let dc = GetDC(None);
    let lines = GetDIBits(dc, bitmap, 0, h as u32, Some(data.as_mut_ptr().cast()), &mut header, DIB_RGB_COLORS);
    ReleaseDC(None, dc);
    if lines == 0 {
        return None;
    }
    to_rgba(&mut data);
    Some((w as u32, h as u32, data))
}

/// BGRA dengan warna yang sudah dikalikan alfa menjadi RGBA biasa.
fn to_rgba(data: &mut [u8]) {
    // Ikon lama tanpa saluran alfa dianggap buram seluruhnya.
    let no_alpha = data.chunks_exact(4).all(|p| p[3] == 0);
    for p in data.chunks_exact_mut(4) {
        p.swap(0, 2);
        if no_alpha {
            p[3] = 255;
        } else if p[3] > 0 && p[3] < 255 {
            let a = u16::from(p[3]);
            for c in &mut p[..3] {
                *c = (u16::from(*c) * 255 / a).min(255) as u8;
            }
        }
    }
}

fn png_url(w: u32, h: u32, rgba: &[u8]) -> Option<String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(rgba).ok()?;
    writer.finish().ok()?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(out)))
}

fn parse(n: &UserNotification, icons: &mut HashMap<String, Option<String>>) -> windows::core::Result<WinNotification> {
    let id = n.Id()?;
    let info = n.AppInfo().ok();
    let app_id = info
        .as_ref()
        .and_then(|i| i.AppUserModelId().ok())
        .map(|s| s.to_string())
        .unwrap_or_default();
    let app = info
        .as_ref()
        .and_then(|i| i.DisplayInfo().ok())
        .and_then(|d| d.DisplayName().ok())
        .map(|s| s.to_string())
        .unwrap_or_default();
    let mut texts = Vec::new();
    if let Ok(binding) = n.Notification()?.Visual()?.GetBinding(&KnownNotificationBindings::ToastGeneric()?) {
        for t in binding.GetTextElements()? {
            let s = t.Text()?.to_string();
            if !s.trim().is_empty() {
                texts.push(s.trim().to_string());
            }
        }
    }
    let title = texts.first().cloned().unwrap_or_default();
    let body = texts.iter().skip(1).cloned().collect::<Vec<_>>().join("\n");
    let icon = icons
        .entry(app_id.clone())
        .or_insert_with(|| info.as_ref().and_then(|i| logo(i).ok()).or_else(|| shell_icon(&app_id)))
        .clone();
    Ok(WinNotification { id, app, app_id, title, body, icon })
}

fn current(listener: &UserNotificationListener) -> windows::core::Result<Vec<UserNotification>> {
    let list = listener.GetNotificationsAsync(NotificationKinds::Toast)?.get()?;
    Ok(list.into_iter().collect())
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        audio::com_init();
        let Ok(listener) = UserNotificationListener::Current() else { return };
        // Notifikasi yang sudah ada saat poni dinyalakan tidak dimunculkan lagi.
        let mut seen: Option<HashSet<u32>> = None;
        let mut icons = HashMap::new();
        let mut asked = false;
        loop {
            std::thread::sleep(crate::eco::stretch(Duration::from_millis(1200)));
            if !ENABLED.load(Ordering::SeqCst) {
                seen = None;
                continue;
            }
            let status = listener.GetAccessStatus().unwrap_or(UserNotificationListenerAccessStatus::Denied);
            if status != UserNotificationListenerAccessStatus::Allowed {
                if !asked && status == UserNotificationListenerAccessStatus::Unspecified {
                    asked = true;
                    let _ = listener.RequestAccessAsync().and_then(|op| op.get());
                }
                continue;
            }
            let Ok(items) = current(&listener) else { continue };
            let ids: HashSet<u32> = items.iter().filter_map(|n| n.Id().ok()).collect();
            if let Some(old) = &seen {
                let mut fresh: Vec<&UserNotification> =
                    items.iter().filter(|n| n.Id().is_ok_and(|id| !old.contains(&id))).collect();
                fresh.sort_by_key(|n| n.Id().unwrap_or(0));
                // Bila banyak sekaligus (laptop baru bangun), cukup lima yang terakhir.
                let skip = fresh.len().saturating_sub(5);
                for n in fresh.into_iter().skip(skip) {
                    if let Ok(item) = parse(n, &mut icons) {
                        if !item.title.is_empty() || !item.body.is_empty() {
                            let _ = app.emit_to("main", "win-notification", item);
                        }
                    }
                }
            }
            seen = Some(ids);
        }
    });
}

#[tauri::command]
pub fn set_notifications(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
}

/// "allowed", "denied", atau "unknown". Dipakai Pengaturan untuk memberi petunjuk.
#[tauri::command]
pub async fn notification_access() -> String {
    tauri::async_runtime::spawn_blocking(|| {
        audio::com_init();
        match UserNotificationListener::Current().and_then(|l| l.GetAccessStatus()) {
            Ok(UserNotificationListenerAccessStatus::Allowed) => "allowed",
            Ok(UserNotificationListenerAccessStatus::Denied) => "denied",
            _ => "unknown",
        }
        .to_string()
    })
    .await
    .unwrap_or_else(|_| "unknown".into())
}

/// Buka aplikasi pengirim notifikasi.
#[tauri::command]
pub fn open_app(app_id: String) -> Result<(), String> {
    if !valid_app_id(&app_id) {
        return Err("aplikasi tidak dikenal".into());
    }
    std::process::Command::new("explorer.exe")
        .arg(format!("shell:AppsFolder\\{app_id}"))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub(crate) fn valid_app_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 300
        && !id.contains("..")
        && id.chars().all(|c| !c.is_control() && !matches!(c, '"' | '<' | '>' | '|' | '*' | '?' | '/' | ':'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warna_ikon_dibalik_dan_alfa_dipulihkan() {
        // Satu piksel biru setengah tembus, satu piksel merah buram.
        let mut data = vec![128, 0, 0, 128, 0, 0, 255, 255];
        to_rgba(&mut data);
        assert_eq!(data, [0, 0, 255, 128, 255, 0, 0, 255]);
        let mut old = vec![10, 20, 30, 0];
        to_rgba(&mut old);
        assert_eq!(old, [30, 20, 10, 255]);
        assert!(png_url(2, 1, &data).unwrap().starts_with("data:image/png;base64,iVBOR"));
    }

    #[test]
    fn id_aplikasi_aneh_ditolak() {
        assert!(valid_app_id("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App"));
        assert!(valid_app_id("Chrome"));
        assert!(valid_app_id(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe"));
        assert!(!valid_app_id(""));
        assert!(!valid_app_id(r"..\..\evil"));
        assert!(!valid_app_id("https://contoh"));
        assert!(!valid_app_id("a\"b"));
    }

    /// Uji manual: hanya menghitung notifikasi yang ada, tanpa menampilkan isinya.
    #[test]
    #[ignore]
    fn daftar_notifikasi_terbaca() {
        audio::com_init();
        let l = UserNotificationListener::Current().unwrap();
        println!("akses: {:?}", l.GetAccessStatus());
        let items = current(&l).unwrap();
        let mut icons = HashMap::new();
        let parsed: Vec<_> = items.iter().filter_map(|n| parse(n, &mut icons).ok()).collect();
        println!(
            "{} notifikasi, {} terbaca, {} punya judul, {} aplikasi punya ikon",
            items.len(),
            parsed.len(),
            parsed.iter().filter(|p| !p.title.is_empty()).count(),
            icons.values().filter(|i| i.is_some()).count(),
        );
        assert_eq!(items.len(), parsed.len());
    }
}
