//! Mode hemat otomatis: Cilukba mengalah saat laptop sedang sibuk atau Penghemat Baterai menyala.
//! Saat itu gerakan dikurangi dan pekerjaan latar dijarangkan, supaya tidak menambah beban.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::GetSystemTimes;

/// Pengaturan "Hemat otomatis".
static AUTO: AtomicBool = AtomicBool::new(true);
/// Laptop sedang sibuk atau Penghemat Baterai menyala, apa pun pengaturannya.
static STRAINED: AtomicBool = AtomicBool::new(false);
/// Hasil akhir yang sudah dikirim ke tampilan: pengaturan menyala dan laptop sedang tertekan.
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Sedang mengalah.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Jeda pekerjaan latar diperpanjang dua kali lipat selama mengalah.
pub fn stretch(period: Duration) -> Duration {
    if active() {
        period * 2
    } else {
        period
    }
}

pub fn set_auto_flag(on: bool) {
    AUTO.store(on, Ordering::SeqCst);
}

fn publish(app: &AppHandle) {
    let now = AUTO.load(Ordering::SeqCst) && STRAINED.load(Ordering::SeqCst);
    if ACTIVE.swap(now, Ordering::SeqCst) != now {
        let _ = app.emit_to("main", "eco", now);
    }
}

#[tauri::command]
pub fn set_auto_eco(app: AppHandle, on: bool) {
    set_auto_flag(on);
    publish(&app);
}

#[tauri::command]
pub fn eco_state() -> bool {
    active()
}

/// Pemakaian prosesor di atas ini, cukup lama, dianggap sibuk.
const ENTER_BUSY: f64 = 85.0;
/// Pemakaian di bawah ini, cukup lama, dianggap lengang kembali.
const EXIT_BUSY: f64 = 60.0;
const ENTER_AFTER: f64 = 6.0;
const EXIT_AFTER: f64 = 8.0;

/// Memutuskan kapan mulai dan berhenti mengalah. Ada dua ambang dan jeda supaya tidak
/// bolak-balik: bila Cilukba sendiri ikut menyumbang beban, mengalah menurunkannya,
/// dan itu tidak boleh langsung dianggap laptop sudah lengang.
#[derive(Default)]
struct Governor {
    busy_for: f64,
    calm_for: f64,
    strained: bool,
}

impl Governor {
    /// `busy` persen pemakaian prosesor seluruh laptop, `saver` Penghemat Baterai menyala,
    /// `dt` detik sejak pembacaan terakhir. Mengembalikan apakah sedang tertekan.
    fn update(&mut self, busy: f64, saver: bool, dt: f64) -> bool {
        if saver {
            // Pilihan pengguna sendiri: langsung berlaku, dan lengang dihitung setelah dimatikan.
            (self.busy_for, self.calm_for, self.strained) = (0.0, 0.0, true);
        } else if busy >= ENTER_BUSY {
            self.busy_for += dt;
            self.calm_for = 0.0;
            if self.busy_for >= ENTER_AFTER {
                self.strained = true;
            }
        } else if busy < EXIT_BUSY {
            self.calm_for += dt;
            self.busy_for = 0.0;
            if self.calm_for >= EXIT_AFTER {
                self.strained = false;
            }
        } else {
            // Di antara dua ambang: keadaan bertahan, hitungan mulai dari awal.
            (self.busy_for, self.calm_for) = (0.0, 0.0);
        }
        self.strained
    }
}

fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

/// Pemakaian prosesor seluruh laptop sejak pembacaan sebelumnya, 0 sampai 100.
struct CpuLoad(Option<(u64, u64)>);

impl CpuLoad {
    fn read(&mut self) -> Option<f64> {
        let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
        // Waktu kernel sudah termasuk waktu diam.
        let (idle, total) = (ticks(idle), ticks(kernel) + ticks(user));
        let prev = self.0.replace((idle, total))?;
        let (d_idle, d_total) = (idle.saturating_sub(prev.0), total.saturating_sub(prev.1));
        (d_total > 0).then(|| (100.0 * (1.0 - d_idle as f64 / d_total as f64)).clamp(0.0, 100.0))
    }
}

/// Penghemat Baterai Windows sedang menyala.
fn battery_saver() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.SystemStatusFlag == 1
}

const SAMPLE: Duration = Duration::from_secs(2);

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut gov = Governor::default();
        let mut load = CpuLoad(None);
        let _ = load.read();
        loop {
            std::thread::sleep(SAMPLE);
            if let Some(busy) = load.read() {
                STRAINED.store(gov.update(busy, battery_saver(), SAMPLE.as_secs_f64()), Ordering::SeqCst);
                publish(&app);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jalankan `seconds` detik pada beban tetap; hasil terakhir.
    fn run(g: &mut Governor, busy: f64, saver: bool, seconds: u32) -> bool {
        let mut last = g.strained;
        for _ in 0..seconds / 2 {
            last = g.update(busy, saver, 2.0);
        }
        last
    }

    #[test]
    fn mengalah_setelah_sibuk_cukup_lama() {
        let mut g = Governor::default();
        assert!(!run(&mut g, 100.0, false, 4), "baru sebentar sibuk");
        assert!(run(&mut g, 100.0, false, 4), "enam detik lebih");
    }

    #[test]
    fn lonjakan_singkat_tidak_dihitung() {
        let mut g = Governor::default();
        assert!(!run(&mut g, 100.0, false, 4));
        assert!(!run(&mut g, 30.0, false, 2));
        assert!(!run(&mut g, 100.0, false, 4), "hitungan sibuk mulai dari awal");
    }

    #[test]
    fn kembali_normal_setelah_lengang_cukup_lama() {
        let mut g = Governor::default();
        assert!(run(&mut g, 100.0, false, 8));
        assert!(run(&mut g, 20.0, false, 6), "belum cukup lengang");
        assert!(!run(&mut g, 20.0, false, 4));
    }

    #[test]
    fn beban_menengah_menjaga_keadaan() {
        let mut g = Governor::default();
        assert!(run(&mut g, 100.0, false, 8));
        // Antara 60 dan 85 persen: tetap mengalah, tidak mendekati keluar.
        assert!(run(&mut g, 70.0, false, 60));
        let mut calm = Governor::default();
        assert!(!run(&mut calm, 70.0, false, 60), "dan tidak mulai mengalah juga");
    }

    #[test]
    fn penghemat_baterai_langsung_berlaku() {
        let mut g = Governor::default();
        assert!(run(&mut g, 5.0, true, 2));
        assert!(run(&mut g, 5.0, false, 6), "sesudah dimatikan, lengang dihitung dari awal");
        assert!(!run(&mut g, 5.0, false, 4));
    }

    #[test]
    fn jeda_diperpanjang_hanya_saat_mengalah() {
        ACTIVE.store(false, Ordering::SeqCst);
        assert_eq!(stretch(Duration::from_millis(500)), Duration::from_millis(500));
        ACTIVE.store(true, Ordering::SeqCst);
        assert_eq!(stretch(Duration::from_millis(500)), Duration::from_secs(1));
        ACTIVE.store(false, Ordering::SeqCst);
    }

    #[test]
    fn pemakaian_prosesor_dari_selisih_waktu() {
        let mut c = CpuLoad(None);
        let first = c.read();
        assert!(first.is_none(), "pembacaan pertama hanya menyimpan");
        std::thread::sleep(Duration::from_millis(200));
        let load = c.read().expect("pembacaan kedua");
        assert!((0.0..=100.0).contains(&load), "{load}");
    }
}
