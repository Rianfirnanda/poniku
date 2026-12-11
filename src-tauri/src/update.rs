//! Pembaruan otomatis: periksa rilis terbaru di GitHub, unduh, lalu pasang.
//! Pemasang hanya dijalankan bila tanda tangannya cocok dengan kunci di tauri.conf.json.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Update, UpdaterExt};

static BUSY: AtomicBool = AtomicBool::new(false);

#[derive(Serialize)]
pub struct UpdateInfo {
    version: String,
    /// false untuk versi tanpa instal: pengguna harus mengunduh sendiri.
    installable: bool,
}

/// Versi yang dipasang lewat pemasang punya pencopot di sebelahnya.
fn installed() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("uninstall.exe").is_file()))
        .unwrap_or(false)
}

async fn find(app: &AppHandle) -> Result<Option<Update>, String> {
    let handle = app.clone();
    app.updater_builder()
        .timeout(Duration::from_secs(300))
        .on_before_exit(move || {
            // Rekaman disimpan dulu, dan ikon tray lama tidak ditinggalkan.
            crate::recorder::stop(&handle);
            handle.cleanup_before_exit();
        })
        .build()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())
}

/// Kosong bila sudah memakai versi terbaru.
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    Ok(find(&app).await?.map(|u| UpdateInfo { version: u.version.clone(), installable: installed() }))
}

/// Unduh dan pasang versi terbaru. Bila berhasil, Cilukba tertutup lalu dibuka lagi oleh pemasang.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    if !installed() {
        return Err("PORTABLE".into());
    }
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("BUSY".into());
    }
    let result = install(&app).await;
    BUSY.store(false, Ordering::SeqCst);
    result
}

async fn install(app: &AppHandle) -> Result<(), String> {
    let Some(update) = find(app).await? else {
        return Err("NONE".into());
    };
    let (mut got, mut shown) = (0u64, 0u64);
    update
        .download_and_install(
            |chunk, total| {
                got += chunk as u64;
                if let Some(total) = total.filter(|t| *t > 0) {
                    let percent = (got * 100 / total).min(100);
                    if percent != shown {
                        shown = percent;
                        let _ = app.emit("update-progress", percent);
                    }
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())
}
