//! Pantau internet: setiap beberapa detik membuka sambungan singkat ke server publik
//! (Cloudflare, cadangan Google) dan mengukur lamanya. Tidak ada data yang dikirim.

use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};

pub static ENABLED: AtomicBool = AtomicBool::new(true);

const TARGETS: [[u8; 4]; 2] = [[1, 1, 1, 1], [8, 8, 8, 8]];

/// Lama menyambung dalam milidetik, atau kosong bila semua tujuan tidak terjangkau.
fn ping() -> Option<u32> {
    TARGETS.iter().find_map(|ip| {
        let started = Instant::now();
        TcpStream::connect_timeout(&SocketAddr::from((*ip, 443)), Duration::from_secs(3)).ok()?;
        Some(started.elapsed().as_millis() as u32)
    })
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        loop {
            let mut wait = 8;
            if ENABLED.load(Ordering::SeqCst) {
                let ms = ping();
                // Saat gagal, periksa lebih sering supaya cepat tahu kapan tersambung lagi.
                if ms.is_none() {
                    wait = 3;
                }
                let _ = app.emit_to("main", "net-sample", ms);
            }
            std::thread::sleep(Duration::from_secs(wait));
        }
    });
}

#[tauri::command]
pub fn set_net_watch(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
}
