//! Menyimpan kunci Gemini terenkripsi dengan Windows Data Protection (DPAPI).
use std::fs;
use std::path::PathBuf;

use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

fn path(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?;
    let _ = fs::create_dir_all(&dir);
    Some(dir.join("gemini.key"))
}

fn blob_to_vec(b: &CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if b.pbData.is_null() {
        return Vec::new();
    }
    let v = unsafe { std::slice::from_raw_parts(b.pbData, b.cbData as usize) }.to_vec();
    unsafe {
        let _ = LocalFree(Some(HLOCAL(b.pbData as *mut core::ffi::c_void)));
    }
    v
}

fn protect(data: &[u8]) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe { CryptProtectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }.ok()?;
    Some(blob_to_vec(&out))
}

fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe { CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }.ok()?;
    Some(blob_to_vec(&out))
}

pub fn load_key(app: &AppHandle) -> Option<String> {
    load_key_file(&path(app)?)
}

pub fn load_key_file(file: &std::path::Path) -> Option<String> {
    let raw = fs::read_to_string(file).ok()?;
    let enc = base64::engine::general_purpose::STANDARD.decode(raw.trim()).ok()?;
    let plain = unprotect(&enc)?;
    let s = String::from_utf8(plain).ok()?;
    (!s.trim().is_empty()).then(|| s.trim().to_string())
}

#[derive(Serialize)]
pub struct KeyStatus {
    set: bool,
    hint: String,
}

#[tauri::command]
pub fn api_key_status(app: AppHandle) -> KeyStatus {
    match load_key(&app) {
        Some(k) => {
            let tail: String = k.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
            KeyStatus { set: true, hint: format!("••••{tail}") }
        }
        None => KeyStatus { set: false, hint: String::new() },
    }
}

#[tauri::command]
pub fn set_api_key(app: AppHandle, key: String) -> Result<(), String> {
    let p = path(&app).ok_or("Folder data tidak ditemukan")?;
    let key = key.trim();
    if key.is_empty() {
        let _ = fs::remove_file(p);
        return Ok(());
    }
    let enc = protect(key.as_bytes()).ok_or("Gagal mengenkripsi kunci")?;
    fs::write(p, base64::engine::general_purpose::STANDARD.encode(enc)).map_err(|e| e.to_string())
}
