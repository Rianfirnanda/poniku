//! Menerima file yang diseret ke poni.
//!
//! Penerima bawaan Tauri tidak cukup: WebView2 menghapusnya dari jendela anak yang
//! berada tepat di bawah kursor, sehingga file yang dijatuhkan tidak pernah sampai.
//! Di sini setiap jendela anak dipasangi penerima sendiri dan diperiksa ulang berkala.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows::core::{implement, w, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM, POINTL};
use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
use windows::Win32::System::Ole::{
    IDropTarget, IDropTarget_Impl, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_HDROP, DROPEFFECT,
    DROPEFFECT_COPY, DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetPropW};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum FileDrag {
    Enter,
    Leave,
    Drop { paths: Vec<String> },
}

#[implement(IDropTarget)]
struct Target {
    send: Box<dyn Fn(FileDrag)>,
    /// Yang sedang diseret berupa file.
    files: Cell<bool>,
}

impl Target {
    fn create(send: impl Fn(FileDrag) + 'static) -> IDropTarget {
        Target { send: Box::new(send), files: Cell::new(false) }.into()
    }
}

/// Daftar file di dalam isi seretan; kosong bila yang diseret bukan file.
fn paths(data: &IDataObject) -> Vec<String> {
    let format = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    unsafe {
        let Ok(mut medium) = data.GetData(&format) else { return Vec::new() };
        let drop = HDROP(medium.u.hGlobal.0);
        let list = (0..DragQueryFileW(drop, u32::MAX, None))
            .map(|i| {
                let mut name = vec![0u16; DragQueryFileW(drop, i, None) as usize + 1];
                let len = DragQueryFileW(drop, i, Some(&mut name)) as usize;
                String::from_utf16_lossy(&name[..len])
            })
            .collect();
        ReleaseStgMedium(&mut medium);
        list
    }
}

#[allow(non_snake_case)]
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(
        &self,
        data: windows::core::Ref<'_, IDataObject>,
        _keys: MODIFIERKEYS_FLAGS,
        _point: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        let files = data.as_ref().is_some_and(|d| !paths(d).is_empty());
        self.files.set(files);
        unsafe { *effect = if files { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        if files {
            (self.send)(FileDrag::Enter);
        }
        Ok(())
    }

    fn DragOver(
        &self,
        _keys: MODIFIERKEYS_FLAGS,
        _point: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        unsafe { *effect = if self.files.get() { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        if self.files.replace(false) {
            (self.send)(FileDrag::Leave);
        }
        Ok(())
    }

    fn Drop(
        &self,
        data: windows::core::Ref<'_, IDataObject>,
        _keys: MODIFIERKEYS_FLAGS,
        _point: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        let list = data.as_ref().map(paths).unwrap_or_default();
        self.files.set(false);
        unsafe { *effect = if list.is_empty() { DROPEFFECT_NONE } else { DROPEFFECT_COPY } };
        (self.send)(FileDrag::Drop { paths: list });
        Ok(())
    }
}

thread_local! {
    /// Per jendela: nilai pendaftaran milik kita (untuk tahu bila diganti) dan penerimanya.
    static REGISTERED: RefCell<HashMap<isize, (isize, IDropTarget)>> = RefCell::default();
}

fn registration(h: HWND) -> isize {
    unsafe { GetPropW(h, w!("OleDropTargetInterface")) }.0 as isize
}

unsafe extern "system" fn collect(h: HWND, list: LPARAM) -> BOOL {
    (*(list.0 as *mut Vec<HWND>)).push(h);
    true.into()
}

/// Pasang penerima di jendela poni dan semua anaknya yang belum punya milik kita.
/// Harus dipanggil di utas jendela; aman dipanggil berulang.
pub fn attach(app: &AppHandle, notch: HWND) {
    let mut windows = vec![notch];
    unsafe {
        let _ = EnumChildWindows(Some(notch), Some(collect), LPARAM(&mut windows as *mut Vec<HWND> as isize));
    }
    REGISTERED.with_borrow_mut(|done| {
        for h in windows {
            let current = registration(h);
            if current != 0 && done.get(&(h.0 as isize)).is_some_and(|(ours, _)| *ours == current) {
                continue;
            }
            let app = app.clone();
            let target = Target::create(move |event| {
                let _ = app.emit_to("main", "file-drag", event);
            });
            unsafe {
                let _ = RevokeDragDrop(h);
                if RegisterDragDrop(h, &target).is_ok() {
                    done.insert(h.0 as isize, (registration(h), target));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

    #[test]
    fn file_yang_dijatuhkan_diteruskan() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let file = std::env::temp_dir().join("cilukba uji jatuh.txt");
        std::fs::write(&file, "uji").unwrap();
        let data = crate::dragout::data_object(&file).unwrap();

        let got = Rc::new(RefCell::new(Vec::new()));
        let sink = got.clone();
        let target = Target::create(move |e| sink.borrow_mut().push(e));
        let mut effect = DROPEFFECT_COPY;
        unsafe {
            target.DragEnter(&data, MODIFIERKEYS_FLAGS(1), Default::default(), &mut effect).unwrap();
            assert_eq!(effect, DROPEFFECT_COPY);
            target.Drop(&data, MODIFIERKEYS_FLAGS(0), Default::default(), &mut effect).unwrap();
        }

        let events = got.borrow();
        assert_eq!(events[0], FileDrag::Enter);
        let FileDrag::Drop { paths } = &events[1] else { panic!("tidak ada file: {events:?}") };
        assert_eq!(paths.len(), 1);
        assert!(paths[0].ends_with("cilukba uji jatuh.txt"), "{}", paths[0]);
        let _ = std::fs::remove_file(&file);
    }
}
