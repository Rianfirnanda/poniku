//! Penyimpanan data lokal (pengaturan, to-do, dll.) sebagai file JSON di folder data aplikasi.
use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

fn file(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit()) {
        return Err("nama data tidak valid".into());
    }
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{name}.json")))
}

pub fn read(app: &AppHandle, name: &str) -> Option<Value> {
    let p = file(app, name).ok()?;
    let s = fs::read_to_string(p).ok()?;
    serde_json::from_str(&s).ok()
}

#[derive(Serialize, Clone)]
struct Changed {
    name: String,
    value: Value,
}

#[tauri::command]
pub fn load_json(app: AppHandle, name: String) -> Option<Value> {
    read(&app, &name)
}

#[tauri::command]
pub fn save_json(app: AppHandle, name: String, value: Value) -> Result<(), String> {
    let p = file(&app, &name)?;
    let tmp = p.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
    let _ = app.emit("data-changed", Changed { name, value });
    Ok(())
}
