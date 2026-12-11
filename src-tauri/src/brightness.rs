//! Kecerahan layar laptop lewat perangkat \\.\LCD (tidak butuh hak admin).
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;

const QUERY: u32 = 0x0023_0498; // IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS
const SET: u32 = 0x0023_049C; // IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS

#[repr(C)]
#[derive(Default)]
struct DisplayBrightness {
    /// 1 = tersambung listrik, 2 = baterai, 3 = keduanya.
    policy: u8,
    ac: u8,
    dc: u8,
}

fn open() -> Option<HANDLE> {
    unsafe {
        CreateFileW(
            w!(r"\\.\LCD"),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .ok()
    }
}

/// Persen kecerahan, kosong bila layar tidak mendukung (misalnya monitor PC).
pub fn get() -> Option<u8> {
    let h = open()?;
    let mut out = DisplayBrightness::default();
    let mut n = 0u32;
    let res = unsafe {
        DeviceIoControl(
            h,
            QUERY,
            None,
            0,
            Some(&mut out as *mut _ as *mut core::ffi::c_void),
            std::mem::size_of::<DisplayBrightness>() as u32,
            Some(&mut n),
            None,
        )
    };
    unsafe {
        let _ = CloseHandle(h);
    }
    res.ok()?;
    Some(if out.policy == 2 { out.dc } else { out.ac }.min(100))
}

pub fn set(value: u8) -> Result<(), String> {
    let h = open().ok_or("UNSUPPORTED")?;
    let v = value.min(100);
    let data = DisplayBrightness { policy: 3, ac: v, dc: v };
    let mut n = 0u32;
    let res = unsafe {
        DeviceIoControl(
            h,
            SET,
            Some(&data as *const _ as *const core::ffi::c_void),
            std::mem::size_of::<DisplayBrightness>() as u32,
            None,
            0,
            Some(&mut n),
            None,
        )
    };
    unsafe {
        let _ = CloseHandle(h);
    }
    res.map_err(|e| e.message())
}
