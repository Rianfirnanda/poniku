//! Volume speaker dan mikrofon lewat Core Audio Windows.
use serde::Serialize;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCapture, eCommunications, eConsole, eRender, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator,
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
