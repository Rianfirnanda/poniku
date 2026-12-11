//! Tombol cepat: daftar aplikasi dari menu Start, ikonnya, dan cara membukanya.
//! Tujuan ditulis "app:<id aplikasi>", alamat web, atau lokasi file/folder.

use serde::Serialize;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, SHGetKnownFolderItem, KF_FLAG_DEFAULT,
    SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};

use crate::{audio, notifications};

#[derive(Serialize)]
pub struct AppEntry {
    name: String,
    target: String,
}

unsafe fn text(item: &IShellItem, kind: SIGDN) -> Option<String> {
    let raw = item.GetDisplayName(kind).ok()?;
    let s = raw.to_string().ok();
    CoTaskMemFree(Some(raw.0 as *const _));
    s
}

fn apps() -> windows::core::Result<Vec<AppEntry>> {
    let mut found = Vec::new();
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut slot = [None];
            let mut got = 0;
            if items.Next(&mut slot, Some(&mut got)).is_err() || got == 0 {
                break;
            }
            let Some(item) = slot[0].take() else { break };
            let (Some(name), Some(id)) = (text(&item, SIGDN_NORMALDISPLAY), text(&item, SIGDN_PARENTRELATIVEPARSING)) else {
                continue;
            };
            // Tautan web dan pencopot di menu Start bukan aplikasi yang ingin dibuka.
            if notifications::valid_app_id(&id) && !name.to_lowercase().starts_with("uninstall") {
                found.push(AppEntry { name, target: format!("app:{id}") });
            }
        }
    }
    found.sort_by_key(|a| a.name.to_lowercase());
    Ok(found)
}

#[tauri::command]
pub async fn list_apps() -> Result<Vec<AppEntry>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        audio::com_init();
        apps().map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Ikon aplikasi, file, atau folder sebagai gambar. Kosong untuk alamat web.
#[tauri::command]
pub async fn shortcut_icon(target: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        audio::com_init();
        match target.strip_prefix("app:") {
            Some(id) if notifications::valid_app_id(id) => notifications::item_icon(&format!("shell:AppsFolder\\{id}")),
            None if std::path::Path::new(&target).is_absolute() => notifications::item_icon(&target),
            _ => None,
        }
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub fn launch_shortcut(target: String) -> Result<(), String> {
    if let Some(id) = target.strip_prefix("app:") {
        return notifications::open_app(id.to_string());
    }
    if target.starts_with("https://") || target.starts_with("http://") {
        return crate::open_url(target);
    }
    crate::open_path(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uji manual: membaca daftar aplikasi dan ikon dari Windows.
    #[test]
    #[ignore]
    fn daftar_aplikasi_dan_ikon_terbaca() {
        audio::com_init();
        let list = apps().unwrap();
        let with_icon = list
            .iter()
            .take(20)
            .filter(|a| notifications::item_icon(&format!("shell:AppsFolder\\{}", &a.target[4..])).is_some())
            .count();
        println!("{} aplikasi, {with_icon} dari 20 pertama punya ikon", list.len());
        assert!(list.len() > 5);
        assert!(with_icon > 10);
    }
}
