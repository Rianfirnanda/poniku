//! Jalankan saat Windows menyala. Selalu ditulis untuk pengguna saat ini (HKCU),
//! sama seperti cara Poniku dipasang, sehingga tidak butuh hak admin.
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
};

const KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("Poniku");

fn command() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(format!("\"{}\" --autostart", exe.display()))
}

fn current_value() -> Option<String> {
    let mut size = 0u32;
    unsafe {
        if RegGetValueW(HKEY_CURRENT_USER, KEY, NAME, RRF_RT_REG_SZ, None, None, Some(&mut size)) != ERROR_SUCCESS {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        if RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

pub fn is_enabled() -> bool {
    current_value().is_some()
}

pub fn enable() -> Result<(), String> {
    let wide: Vec<u16> = command()?.encode_utf16().chain(std::iter::once(0)).collect();
    let res = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            REG_SZ.0,
            Some(wide.as_ptr().cast()),
            (wide.len() * 2) as u32,
        )
    };
    if res == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!("Gagal menyimpan pengaturan mulai otomatis ({})", res.0))
    }
}

pub fn disable() -> Result<(), String> {
    let res = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, NAME) };
    if res == ERROR_SUCCESS || current_value().is_none() {
        Ok(())
    } else {
        Err(format!("Gagal mematikan mulai otomatis ({})", res.0))
    }
}

/// Bila Poniku dipindah atau diperbarui ke lokasi lain, arahkan entri ke exe yang sekarang.
pub fn repair() {
    if let (Some(v), Ok(cmd)) = (current_value(), command()) {
        if v != cmd {
            let _ = enable();
        }
    }
}

#[cfg(test)]
mod tests {
    /// Uji manual: menulis lalu menghapus entri Run milik pengguna saat ini.
    #[test]
    #[ignore]
    fn tulis_dan_hapus() {
        let had = super::current_value();
        super::enable().unwrap();
        assert_eq!(super::current_value(), Some(super::command().unwrap()));
        assert!(super::is_enabled());
        super::disable().unwrap();
        assert!(!super::is_enabled());
        assert!(had.is_none(), "sebelumnya sudah ada entri: {had:?}");
    }
}
