//! Menyeret file dari Shelf ke aplikasi lain, misalnya ke folder, WhatsApp, atau email.
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Emitter, Manager};
use windows::core::HSTRING;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::{IDropSource, DROPEFFECT_COPY, DROPEFFECT_LINK};
use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop};

use crate::win;

/// Isi seretan, sama seperti saat file diseret dari File Explorer.
pub(crate) fn data_object(path: &Path) -> windows::core::Result<IDataObject> {
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None)?;
        item.BindToHandler(None, &BHID_DataObject)
    }
}

/// Dipanggil selagi tombol mouse masih ditahan. Selesainya dikabarkan lewat `file-drag-end`.
#[tauri::command]
pub fn drag_file_out(app: AppHandle, path: String) -> Result<(), String> {
    let path = PathBuf::from(path);
    if !path.is_absolute() || !path.exists() {
        return Err("NOT_FOUND".into());
    }
    let handle = app.clone();
    // Dimulai di utas jendela, di luar penanganan pesan tampilan.
    app.run_on_main_thread(move || {
        if let Some(raw) = handle.get_webview_window("main").and_then(|w| w.hwnd().ok()) {
            // Hanya menyalin atau membuat pintasan: file asli tidak pernah dipindah.
            let _ = data_object(&path).and_then(|data| unsafe {
                SHDoDragDrop(
                    Some(win::hwnd(raw.0 as isize)),
                    &data,
                    None::<&IDropSource>,
                    DROPEFFECT_COPY | DROPEFFECT_LINK,
                )
            });
        }
        let _ = handle.emit_to("main", "file-drag-end", ());
    })
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::S_OK;
    use windows::Win32::System::Com::{
        CoInitializeEx, COINIT_APARTMENTTHREADED, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL,
    };
    use windows::Win32::System::Ole::CF_HDROP;

    #[test]
    fn isi_seretan_berupa_file() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let file = std::env::temp_dir().join("cilukba uji seret.txt");
        std::fs::write(&file, "uji").unwrap();
        let data = data_object(&file).unwrap();
        let format = FORMATETC {
            cfFormat: CF_HDROP.0,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        };
        assert_eq!(unsafe { data.QueryGetData(&format) }, S_OK);
        let _ = std::fs::remove_file(&file);
    }
}
