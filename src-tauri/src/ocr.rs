//! Salin teks dari layar: pengguna memilih area dengan alat potong layar Windows,
//! lalu teks dibaca dengan OCR bawaan Windows (offline).
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::core::HSTRING;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Security::Cryptography::CryptographicBuffer;
use windows::core::w;
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

use crate::clip;

static CANCEL: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn ocr_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub async fn ocr_capture() -> Result<String, String> {
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("BUSY".into());
    }
    CANCEL.store(false, Ordering::SeqCst);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
        let _ = tx.send(capture());
    });
    let res = tauri::async_runtime::spawn_blocking(move || rx.recv().unwrap_or(Err("Gagal".into())))
        .await
        .unwrap_or_else(|_| Err("Gagal".into()));
    BUSY.store(false, Ordering::SeqCst);
    res
}

fn capture() -> Result<String, String> {
    let mut seen = unsafe { GetClipboardSequenceNumber() };
    std::process::Command::new("explorer.exe")
        .arg("ms-screenclip:")
        .spawn()
        .map_err(|_| "Alat potong layar Windows tidak bisa dibuka".to_string())?;

    let deadline = Instant::now() + Duration::from_secs(60);
    // Bila lapisan alat potong sudah muncul lalu hilang tanpa gambar baru,
    // berarti pengguna membatalkan (Esc atau klik di luar).
    let mut overlay_seen = false;
    let mut overlay_gone: Option<Instant> = None;
    let img = loop {
        if CANCEL.load(Ordering::SeqCst) {
            return Err("CANCELLED".into());
        }
        if Instant::now() > deadline {
            return Err("CANCELLED".into());
        }
        std::thread::sleep(Duration::from_millis(200));
        if overlay_open() {
            overlay_seen = true;
            overlay_gone = None;
        } else if overlay_seen && overlay_gone.is_none() {
            overlay_gone = Some(Instant::now());
        }
        let now = unsafe { GetClipboardSequenceNumber() };
        if now == seen {
            if overlay_gone.is_some_and(|t| t.elapsed() > Duration::from_millis(1500)) {
                return Err("CANCELLED".into());
            }
            continue;
        }
        std::thread::sleep(Duration::from_millis(150));
        if let Ok(mut c) = arboard::Clipboard::new() {
            if let Ok(img) = c.get_image() {
                break img;
            }
        }
        seen = now;
    };
    recognize(img.width, img.height, &img.bytes)
}

fn overlay_open() -> bool {
    unsafe { FindWindowW(None, w!("Snipping Tool Overlay")).is_ok_and(|h| !h.is_invalid()) }
}

fn engine() -> Result<OcrEngine, String> {
    if let Ok(e) = OcrEngine::TryCreateFromUserProfileLanguages() {
        return Ok(e);
    }
    for tag in ["id-ID", "en-US", "en-GB"] {
        if let Ok(lang) = Language::CreateLanguage(&HSTRING::from(tag)) {
            if let Ok(e) = OcrEngine::TryCreateFromLanguage(&lang) {
                return Ok(e);
            }
        }
    }
    Err("OCR Windows belum tersedia. Tambahkan bahasa Inggris di Pengaturan Windows > Waktu & bahasa.".into())
}

fn recognize(w: usize, h: usize, rgba: &[u8]) -> Result<String, String> {
    let text = recognize_text(w, h, rgba)?;
    clip::write_text(&text)?;
    Ok(text)
}

fn recognize_text(w: usize, h: usize, rgba: &[u8]) -> Result<String, String> {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return Err("Gambar kosong".into());
    }
    // Perbesar 2x untuk potongan kecil supaya huruf kecil lebih terbaca.
    let scale = if w * h < 900_000 && w * 2 <= 4000 && h * 2 <= 4000 { 2 } else { 1 };
    let (sw, sh) = (w * scale, h * scale);
    let max = OcrEngine::MaxImageDimension().unwrap_or(10_000) as usize;
    if sw > max || sh > max {
        return Err("Area terlalu besar untuk dibaca".into());
    }
    let mut bgra = vec![0u8; sw * sh * 4];
    for y in 0..sh {
        let sy = y / scale;
        for x in 0..sw {
            let sx = x / scale;
            let s = (sy * w + sx) * 4;
            let d = (y * sw + x) * 4;
            bgra[d] = rgba[s + 2];
            bgra[d + 1] = rgba[s + 1];
            bgra[d + 2] = rgba[s];
            bgra[d + 3] = 255;
        }
    }
    let run = || -> windows::core::Result<String> {
        let buf = CryptographicBuffer::CreateFromByteArray(&bgra)?;
        let bmp = SoftwareBitmap::CreateCopyFromBuffer(&buf, BitmapPixelFormat::Bgra8, sw as i32, sh as i32)?;
        let eng = engine().map_err(|m| windows::core::Error::new(windows::core::HRESULT(-1), m))?;
        let result = eng.RecognizeAsync(&bmp)?.get()?;
        let mut lines = Vec::new();
        for line in result.Lines()? {
            lines.push(line.Text()?.to_string());
        }
        Ok(lines.join("\n"))
    };
    let text = run().map_err(|e| e.message().to_string())?;
    let text = text.trim().to_string();
    if text.is_empty() {
        return Err("EMPTY".into());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    /// Uji manual: CILUKBA_OCR_RAW menunjuk berkas berisi lebar (u32 LE), tinggi (u32 LE), lalu piksel RGBA.
    #[test]
    #[ignore]
    fn membaca_teks_dari_gambar() {
        let path = std::env::var("CILUKBA_OCR_RAW").expect("CILUKBA_OCR_RAW");
        let data = std::fs::read(path).unwrap();
        let w = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize;
        let h = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        unsafe {
            let _ = windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED);
        }
        let text = super::recognize_text(w, h, &data[8..]).unwrap();
        println!("OCR: {text}");
        assert!(text.contains("Cilukba"), "hasil: {text}");
    }

    /// Uji manual: alat potong dibuka lalu ditutup paksa; harus cepat dianggap batal.
    #[test]
    #[ignore]
    fn batal_saat_alat_potong_ditutup() {
        let killer = std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(4));
            let _ = std::process::Command::new("taskkill").args(["/IM", "SnippingTool.exe", "/F"]).output();
        });
        let start = std::time::Instant::now();
        let res = super::capture();
        killer.join().unwrap();
        println!("hasil: {res:?} setelah {:?}", start.elapsed());
        assert_eq!(res, Err("CANCELLED".to_string()));
        assert!(start.elapsed() < std::time::Duration::from_secs(9));
    }
}
