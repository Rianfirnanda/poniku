//! Volume speaker dan mikrofon lewat Core Audio Windows.
use std::sync::mpsc::Sender;

use serde::Serialize;
use windows::core::implement;
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    eCapture, eCommunications, eConsole, eRender, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDIO_VOLUME_NOTIFICATION_DATA,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
};

/// COM harus aktif di setiap thread yang memakai audio. Aman dipanggil berulang.
pub fn com_init() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

pub fn default_device(flow: EDataFlow, role: ERole) -> windows::core::Result<IMMDevice> {
    com_init();
    unsafe {
        let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        list.GetDefaultAudioEndpoint(flow, role)
    }
}

fn device_id(d: &IMMDevice) -> String {
    unsafe {
        match d.GetId() {
            Ok(p) => {
                let s = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
                s
            }
            Err(_) => String::new(),
        }
    }
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
pub struct Level {
    pub value: u8,
    pub muted: bool,
}

pub struct Endpoint {
    pub id: String,
    volume: IAudioEndpointVolume,
}

impl Endpoint {
    fn open(flow: EDataFlow, role: ERole) -> Option<Self> {
        let d = default_device(flow, role).ok()?;
        let volume: IAudioEndpointVolume = unsafe { d.Activate(CLSCTX_ALL, None) }.ok()?;
        Some(Self { id: device_id(&d), volume })
    }

    pub fn speaker() -> Option<Self> {
        Self::open(eRender, eConsole)
    }

    pub fn mic() -> Option<Self> {
        Self::open(eCapture, eCommunications)
    }

    pub fn level(&self) -> Option<Level> {
        unsafe {
            let v = self.volume.GetMasterVolumeLevelScalar().ok()?;
            let muted = self.volume.GetMute().ok()?.as_bool();
            Some(Level { value: (v.clamp(0.0, 1.0) * 100.0).round() as u8, muted })
        }
    }

    pub fn set_volume(&self, value: u8) -> Result<(), String> {
        let v = f32::from(value.min(100)) / 100.0;
        unsafe { self.volume.SetMasterVolumeLevelScalar(v, std::ptr::null()) }.map_err(|e| e.message())
    }

    pub fn set_mute(&self, muted: bool) -> Result<(), String> {
        unsafe { self.volume.SetMute(muted, std::ptr::null()) }.map_err(|e| e.message())
    }

    /// Minta Windows memberi tahu (satu ping ke `tx`) setiap kali volume atau bisu perangkat ini
    /// berubah, sehingga tidak perlu membacanya terus-menerus. Kosong bila perangkat menolak.
    pub fn watch(&self, tx: Sender<()>) -> Option<Watch> {
        let callback: IAudioEndpointVolumeCallback = Ping(tx).into();
        unsafe { self.volume.RegisterControlChangeNotify(&callback) }.ok()?;
        Some(Watch { volume: self.volume.clone(), callback })
    }
}

/// Penerima pemberitahuan dari Windows. Dipanggil dari utas milik Windows, jadi hanya
/// mengirim ping dan segera kembali.
#[implement(IAudioEndpointVolumeCallback)]
struct Ping(Sender<()>);

#[allow(non_snake_case)]
impl IAudioEndpointVolumeCallback_Impl for Ping_Impl {
    fn OnNotify(&self, _data: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

/// Pendaftaran pemberitahuan yang masih berlaku; berhenti sendiri saat dilepas.
pub struct Watch {
    volume: IAudioEndpointVolume,
    callback: IAudioEndpointVolumeCallback,
}

impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = self.volume.UnregisterControlChangeNotify(&self.callback);
        }
    }
}

/// Aplikasi rapat memakai perangkat "komunikasi", aplikasi lain perangkat biasa,
/// jadi keduanya ikut dibisukan.
pub fn set_mic_mute(muted: bool) -> Result<(), String> {
    let mut found = false;
    for role in [eCommunications, eConsole] {
        if let Some(e) = Endpoint::open(eCapture, role) {
            e.set_mute(muted)?;
            found = true;
        }
    }
    if found {
        Ok(())
    } else {
        Err("NO_MIC".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Uji manual: membisukan mikrofon sesaat lalu memulihkannya. Windows harus memberi tahu
    /// kedua kalinya, dan berhenti memberi tahu setelah pendaftaran dilepas.
    #[test]
    #[ignore]
    fn windows_memberi_tahu_saat_mikrofon_berubah() {
        com_init();
        let mic = Endpoint::mic().expect("mikrofon");
        let before = mic.level().unwrap().muted;
        let (tx, rx) = std::sync::mpsc::channel();
        let watch = mic.watch(tx).expect("pendaftaran pemberitahuan");

        set_mic_mute(!before).unwrap();
        let first = rx.recv_timeout(Duration::from_secs(2)).is_ok();
        while rx.try_recv().is_ok() {}
        set_mic_mute(before).unwrap();
        let second = rx.recv_timeout(Duration::from_secs(2)).is_ok();

        drop(watch);
        while rx.try_recv().is_ok() {}
        set_mic_mute(!before).unwrap();
        set_mic_mute(before).unwrap();
        let after_drop = rx.recv_timeout(Duration::from_millis(600)).is_ok();

        assert_eq!(mic.level().unwrap().muted, before, "keadaan mikrofon dipulihkan");
        assert!(first, "tidak ada pemberitahuan saat dibisukan");
        assert!(second, "tidak ada pemberitahuan saat dipulihkan");
        assert!(!after_drop, "masih ada pemberitahuan setelah dilepas");
    }
}
