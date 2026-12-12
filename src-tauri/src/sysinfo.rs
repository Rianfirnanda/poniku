//! Angka ringkas tentang laptop: pemakaian CPU, memori, penyimpanan, dan kecepatan jaringan.
use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;

use crate::procs::{self, TopProc};
use windows::core::w;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SysStats {
    /// 0–100
    pub cpu: f64,
    pub mem_used: u64,
    pub mem_total: u64,
    pub disk_used: u64,
    pub disk_total: u64,
    /// Bita per detik.
    pub net_down: f64,
    pub net_up: f64,
    pub uptime_s: u64,
    /// Proses yang paling banyak memakai prosesor.
    pub top: Vec<TopProc>,
}

struct Prev {
    idle: u64,
    total: u64,
    rx: u64,
    tx: u64,
    at: Instant,
}

static PREV: Mutex<Option<Prev>> = Mutex::new(None);

fn ft(f: FILETIME) -> u64 {
    ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
}

fn cpu_times() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    // Waktu kernel sudah termasuk waktu diam.
    Some((ft(idle), ft(kernel) + ft(user)))
}

/// Jumlah bita masuk dan keluar dari semua kartu jaringan fisik yang sedang tersambung.
fn net_bytes() -> (u64, u64) {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return (0, 0);
    }
    let (mut rx, mut tx) = (0u64, 0u64);
    unsafe {
        let t = &*table;
        let rows = std::slice::from_raw_parts(t.Table.as_ptr(), t.NumEntries as usize);
        for r in rows {
            // Hanya antarmuka fisik yang tersambung (bukan loopback, filter, atau adaptor virtual).
            let hardware = r.InterfaceAndOperStatusFlags._bitfield & 1 != 0;
            if hardware && r.OperStatus == IfOperStatusUp {
                rx += r.InOctets;
                tx += r.OutOctets;
            }
        }
        FreeMibTable(table as *const _);
    }
    (rx, tx)
}

/// Dikerjakan di utas tersendiri: membaca daftar proses tidak boleh menahan jendela.
#[tauri::command]
pub async fn sys_stats() -> SysStats {
    tauri::async_runtime::spawn_blocking(read_stats).await.unwrap_or_default()
}

fn read_stats() -> SysStats {
    let mut s = SysStats::default();
    s.top = procs::top(3);

    let mut mem = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut mem) }.is_ok() {
        s.mem_total = mem.ullTotalPhys;
        s.mem_used = mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys);
    }

    let (mut free, mut total) = (0u64, 0u64);
    if unsafe { GetDiskFreeSpaceExW(w!("C:\\"), None, Some(&mut total), Some(&mut free)) }.is_ok() {
        s.disk_total = total;
        s.disk_used = total.saturating_sub(free);
    }

    s.uptime_s = unsafe { GetTickCount64() } / 1000;

    let (rx, tx) = net_bytes();
    let now = Instant::now();
    if let Some((idle, all)) = cpu_times() {
        if let Ok(mut prev) = PREV.lock() {
            if let Some(p) = prev.as_ref() {
                let dt = all.saturating_sub(p.total);
                let di = idle.saturating_sub(p.idle);
                if dt > 0 {
                    s.cpu = ((dt - di.min(dt)) as f64 / dt as f64 * 100.0).clamp(0.0, 100.0);
                }
                let secs = now.duration_since(p.at).as_secs_f64();
                if secs > 0.05 {
                    s.net_down = rx.saturating_sub(p.rx) as f64 / secs;
                    s.net_up = tx.saturating_sub(p.tx) as f64 / secs;
                }
            }
            *prev = Some(Prev { idle, total: all, rx, tx, at: now });
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angka_masuk_akal() {
        let _ = read_stats();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let s = read_stats();
        assert!(s.mem_total > 0 && s.mem_used <= s.mem_total);
        assert!(s.disk_total > 0 && s.disk_used <= s.disk_total);
        assert!((0.0..=100.0).contains(&s.cpu));
        assert!(s.uptime_s > 0);
    }
}
