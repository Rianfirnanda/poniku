//! Proses yang paling banyak memakai prosesor, untuk halaman Sistem. Hanya dibaca selama
//! halaman itu terbuka, dengan membandingkan waktu prosesor tiap proses antar pembacaan.
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

/// Satu proses (atau gabungan proses sejenis) beserta pemakaian prosesornya.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct TopProc {
    pub name: String,
    /// Persen dari seluruh kapasitas prosesor (semua inti), jadi 100 berarti laptop penuh.
    pub cpu: f64,
}

/// `PROCESSENTRY32W` dari Windows; ukurannya 568 byte pada 64-bit.
#[repr(C)]
struct Entry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    exe: [u16; 260],
}

const TH32CS_SNAPPROCESS: u32 = 2;

// Fungsi daftar proses sengaja dideklarasikan langsung: menyalakan fiturnya di crate `windows`
// memaksa seluruh pustaka Tauri dikompilasi ulang.
#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Process32FirstW(snapshot: HANDLE, entry: *mut Entry) -> i32;
    fn Process32NextW(snapshot: HANDLE, entry: *mut Entry) -> i32;
}

#[derive(Clone, Debug)]
struct Proc {
    pid: u32,
    parent: u32,
    name: String,
    /// Waktu proses dibuat; membedakan proses lama dari proses baru yang memakai nomor yang sama.
    created: u64,
    /// Total waktu prosesor (satuan 100 ns).
    ticks: u64,
}

fn ft(f: FILETIME) -> u64 {
    (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)
}

/// Semua proses yang waktu prosesornya bisa dibaca. Proses milik sistem yang dilindungi dilewati.
fn processes() -> Vec<Proc> {
    let mut out = Vec::new();
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE || snapshot.is_invalid() {
        return out;
    }
    let mut entry = Entry {
        size: std::mem::size_of::<Entry>() as u32,
        usage: 0,
        pid: 0,
        heap: 0,
        module: 0,
        threads: 0,
        parent: 0,
        priority: 0,
        flags: 0,
        exe: [0; 260],
    };
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
    while more {
        let len = entry.exe.iter().position(|&c| c == 0).unwrap_or(entry.exe.len());
        let name = String::from_utf16_lossy(&entry.exe[..len]);
        if let Ok(h) = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, entry.pid) } {
            let (mut created, mut exit, mut kernel, mut user) =
                (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
            if unsafe { GetProcessTimes(h, &mut created, &mut exit, &mut kernel, &mut user) }.is_ok() {
                out.push(Proc {
                    pid: entry.pid,
                    parent: entry.parent,
                    name,
                    created: ft(created),
                    ticks: ft(kernel) + ft(user),
                });
            }
            unsafe {
                let _ = CloseHandle(h);
            }
        }
        more = unsafe { Process32NextW(snapshot, &mut entry) } != 0;
    }
    unsafe {
        let _ = CloseHandle(snapshot);
    }
    out
}

fn logical_cpus() -> u32 {
    let mut info = SYSTEM_INFO::default();
    unsafe { GetSystemInfo(&mut info) };
    info.dwNumberOfProcessors.max(1)
}

/// Nama yang ditampilkan: tanpa ".exe".
fn display(name: &str) -> String {
    match name.len().checked_sub(4).and_then(|i| name.get(i..)) {
        Some(ext) if ext.eq_ignore_ascii_case(".exe") => name[..name.len() - 4].to_string(),
        _ => name.to_string(),
    }
}

/// Pemilik sebuah proses. Semua aplikasi berbasis WebView2 memakai nama berkas yang sama,
/// jadi proses pembantunya dikaitkan ke aplikasi yang menjalankannya.
fn owner<'a>(p: &'a Proc, all: &HashMap<u32, &'a Proc>) -> &'a Proc {
    let mut cur = p;
    for _ in 0..8 {
        if !cur.name.eq_ignore_ascii_case("msedgewebview2.exe") {
            break;
        }
        match all.get(&cur.parent) {
            // Induk harus lebih tua, kalau tidak nomornya sudah dipakai proses lain.
            Some(parent) if parent.created <= cur.created && parent.pid != cur.pid => cur = parent,
            _ => break,
        }
    }
    cur
}

/// Pemakaian prosesor tiap nama selama `secs` detik sejak `prev`, `n` teratas.
fn rank(prev: &HashMap<u32, (u64, u64)>, now: &[Proc], secs: f64, cpus: u32, n: usize) -> Vec<TopProc> {
    if secs <= 0.0 || cpus == 0 {
        return Vec::new();
    }
    let by_pid: HashMap<u32, &Proc> = now.iter().map(|p| (p.pid, p)).collect();
    let mut by_name: HashMap<String, (String, f64)> = HashMap::new();
    for p in now {
        let Some(&(_, before)) = prev.get(&p.pid).filter(|(created, _)| *created == p.created) else {
            continue;
        };
        // Satuan 100 ns menjadi detik prosesor, lalu persen dari kapasitas seluruh inti.
        let used = p.ticks.saturating_sub(before) as f64 / 1e7;
        let share = used / (secs * f64::from(cpus)) * 100.0;
        let who = display(&owner(p, &by_pid).name);
        by_name.entry(who.to_lowercase()).or_insert_with(|| (who, 0.0)).1 += share;
    }
    let mut list: Vec<TopProc> = by_name
        .into_values()
        .filter(|(_, cpu)| *cpu >= 0.05)
        .map(|(name, cpu)| TopProc { name, cpu })
        .collect();
    list.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then_with(|| a.name.cmp(&b.name)));
    list.truncate(n);
    list
}

struct Last {
    at: Instant,
    seen: HashMap<u32, (u64, u64)>,
}

static LAST: Mutex<Option<Last>> = Mutex::new(None);

/// `n` proses terberat sejak pembacaan sebelumnya. Pembacaan pertama hanya mencatat.
pub fn top(n: usize) -> Vec<TopProc> {
    let now = processes();
    let at = Instant::now();
    let seen = now.iter().map(|p| (p.pid, (p.created, p.ticks))).collect();
    let Ok(mut last) = LAST.lock() else { return Vec::new() };
    let list = last
        .as_ref()
        .map(|l| rank(&l.seen, &now, at.duration_since(l.at).as_secs_f64(), logical_cpus(), n))
        .unwrap_or_default();
    *last = Some(Last { at, seen });
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proc(pid: u32, parent: u32, name: &str, created: u64, ticks: u64) -> Proc {
        Proc { pid, parent, name: name.into(), created, ticks }
    }

    /// Catatan awal untuk semua proses: ticks nol.
    fn before(list: &[Proc]) -> HashMap<u32, (u64, u64)> {
        list.iter().map(|p| (p.pid, (p.created, 0))).collect()
    }

    #[test]
    fn ukuran_struktur_sesuai_windows() {
        #[cfg(target_pointer_width = "64")]
        assert_eq!(std::mem::size_of::<Entry>(), 568);
        #[cfg(target_pointer_width = "32")]
        assert_eq!(std::mem::size_of::<Entry>(), 556);
    }

    #[test]
    fn persen_dari_seluruh_kapasitas() {
        // Dua inti, 2 detik: satu proses memakai 1 detik prosesor = 25%.
        let now = [proc(10, 1, "app.exe", 5, 10_000_000)];
        let top = rank(&before(&now), &now, 2.0, 2, 3);
        assert_eq!(top.len(), 1);
        assert!((top[0].cpu - 25.0).abs() < 1e-9, "{:?}", top);
        assert_eq!(top[0].name, "app");
    }

    #[test]
    fn proses_sejenis_digabung_dan_diurutkan() {
        let now = [
            proc(10, 1, "edge.exe", 5, 20_000_000),
            proc(11, 10, "edge.exe", 6, 20_000_000),
            proc(12, 1, "game.exe", 5, 30_000_000),
            proc(13, 1, "sepi.exe", 5, 1_000),
        ];
        let top = rank(&before(&now), &now, 1.0, 4, 2);
        assert_eq!(top.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["edge", "game"]);
        assert!((top[0].cpu - 100.0).abs() < 1e-9, "{:?}", top[0]);
    }

    #[test]
    fn pembantu_webview2_ikut_aplikasinya() {
        let now = [
            proc(100, 1, "rasi-bengkulu.exe", 10, 0),
            proc(101, 100, "msedgewebview2.exe", 11, 40_000_000),
            proc(102, 101, "msedgewebview2.exe", 12, 40_000_000),
            proc(200, 1, "cilukba.exe", 10, 0),
            proc(201, 200, "msedgewebview2.exe", 11, 10_000_000),
        ];
        let top = rank(&before(&now), &now, 1.0, 4, 3);
        assert_eq!(top[0].name, "rasi-bengkulu", "{top:?}");
        assert_eq!(top[1].name, "cilukba", "{top:?}");
        assert!((top[0].cpu - 200.0).abs() < 1e-9);
    }

    #[test]
    fn nomor_yang_dipakai_ulang_tidak_dihitung() {
        let old = [proc(10, 1, "lama.exe", 5, 0)];
        // Nomor sama, waktu dibuat berbeda: proses baru, tidak ada pembanding.
        let now = [proc(10, 1, "baru.exe", 99, 500_000_000)];
        assert!(rank(&before(&old), &now, 1.0, 4, 3).is_empty());
    }

    #[test]
    fn induk_yang_lebih_muda_diabaikan() {
        // Nomor induk dipakai proses lain yang dibuat sesudah anaknya: bukan induk sebenarnya.
        let now = [
            proc(101, 100, "msedgewebview2.exe", 11, 10_000_000),
            proc(100, 1, "lain.exe", 50, 0),
        ];
        let top = rank(&before(&now), &now, 1.0, 1, 3);
        assert_eq!(top[0].name, "msedgewebview2");
    }

    #[test]
    fn ekstensi_exe_dibuang() {
        assert_eq!(display("Cindy.exe"), "Cindy");
        assert_eq!(display("Code.EXE"), "Code");
        assert_eq!(display("System"), "System");
        assert_eq!(display("a"), "a");
    }

    #[test]
    fn membaca_proses_nyata() {
        let _ = top(3);
        // Sedikit kerja supaya ada yang bisa diukur.
        let t = Instant::now();
        let mut x = 0u64;
        while t.elapsed().as_millis() < 250 {
            x = x.wrapping_add(1);
        }
        std::hint::black_box(x);
        let list = top(50);
        assert!(list.windows(2).all(|w| w[0].cpu >= w[1].cpu), "urut menurun: {list:?}");
        assert!(list.iter().all(|p| p.cpu >= 0.0 && !p.name.is_empty()));
        let all = processes();
        assert!(all.iter().any(|p| p.pid == std::process::id()), "proses ini terbaca");
    }
}
