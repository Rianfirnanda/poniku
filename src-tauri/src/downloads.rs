//! Memberi tahu poni saat ada berkas selesai diunduh ke folder Unduhan.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

pub static ENABLED: AtomicBool = AtomicBool::new(true);

#[derive(Serialize, Clone)]
struct Done {
    path: String,
    name: String,
    size: u64,
}

/// Berkas sementara peramban: unduhannya belum selesai.
fn is_partial(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("~$")
        || n.starts_with('.')
        || n == "desktop.ini"
        || [".crdownload", ".part", ".partial", ".tmp", ".download", ".opdownload", ".!ut", ".aria2"]
            .iter()
            .any(|e| n.ends_with(e))
}

/// Daftar berkas biasa (bukan folder atau berkas tersembunyi) beserta ukurannya.
fn list(dir: &Path) -> HashMap<String, u64> {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN_OR_SYSTEM: u32 = 0x2 | 0x4;
    let Ok(entries) = std::fs::read_dir(dir) else { return HashMap::new() };
    entries
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            if !m.is_file() || m.file_attributes() & HIDDEN_OR_SYSTEM != 0 {
                return None;
            }
            Some((e.file_name().to_string_lossy().into_owned(), m.len()))
        })
        .collect()
}

/// Dari isi folder sekarang, tentukan berkas baru yang sudah selesai diunduh.
#[derive(Default)]
struct Watcher {
    known: HashSet<String>,
    /// Berkas baru dan ukurannya pada pemeriksaan sebelumnya.
    waiting: HashMap<String, u64>,
}

impl Watcher {
    fn reset(&mut self, files: &HashMap<String, u64>) {
        self.known = files.keys().cloned().collect();
        self.waiting.clear();
    }

    fn step(&mut self, files: &HashMap<String, u64>) -> Vec<(String, u64)> {
        let mut done = Vec::new();
        for (name, &size) in files {
            if self.known.contains(name) || is_partial(name) {
                continue;
            }
            // Firefox membuat berkas kosong bernama akhir plus berkas ".part" di sebelahnya.
            let busy = files.contains_key(&format!("{name}.part")) || size == 0;
            if !busy && self.waiting.get(name) == Some(&size) {
                self.waiting.remove(name);
                self.known.insert(name.clone());
                done.push((name.clone(), size));
            } else {
                self.waiting.insert(name.clone(), size);
            }
        }
        // Berkas yang sudah dihapus dilupakan supaya unduhan ulang tetap dikabarkan.
        self.known.retain(|n| files.contains_key(n));
        self.waiting.retain(|n, _| files.contains_key(n));
        done.sort();
        done
    }
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let Ok(dir) = app.path().download_dir() else { return };
        let mut watcher = Watcher::default();
        watcher.reset(&list(&dir));
        loop {
            std::thread::sleep(crate::eco::stretch(Duration::from_millis(2000)));
            let files = list(&dir);
            if !ENABLED.load(Ordering::SeqCst) {
                watcher.reset(&files);
                continue;
            }
            let done = watcher.step(&files);
            // Banyak sekaligus berarti disalin atau diekstrak, bukan unduhan.
            if done.len() > 3 {
                continue;
            }
            for (name, size) in done {
                let path = dir.join(&name).to_string_lossy().into_owned();
                let _ = app.emit_to("main", "download-done", Done { path, name, size });
            }
        }
    });
}

#[tauri::command]
pub fn set_download_alerts(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[(&str, u64)]) -> HashMap<String, u64> {
        list.iter().map(|(n, s)| (n.to_string(), *s)).collect()
    }

    #[test]
    fn unduhan_chrome_dikabarkan_setelah_selesai() {
        let mut w = Watcher::default();
        w.reset(&files(&[("lama.pdf", 5)]));
        assert!(w.step(&files(&[("lama.pdf", 5), ("Unconfirmed 1.crdownload", 10)])).is_empty());
        // Selesai: berganti nama. Dikabarkan setelah ukurannya tetap.
        assert!(w.step(&files(&[("lama.pdf", 5), ("buku.pdf", 40)])).is_empty());
        assert_eq!(w.step(&files(&[("lama.pdf", 5), ("buku.pdf", 40)])), vec![("buku.pdf".to_string(), 40)]);
        assert!(w.step(&files(&[("lama.pdf", 5), ("buku.pdf", 40)])).is_empty());
    }

    #[test]
    fn unduhan_firefox_menunggu_berkas_part_hilang() {
        let mut w = Watcher::default();
        w.reset(&files(&[]));
        let jalan = files(&[("film.mp4", 0), ("film.mp4.part", 100)]);
        assert!(w.step(&jalan).is_empty());
        assert!(w.step(&jalan).is_empty());
        let selesai = files(&[("film.mp4", 500)]);
        assert!(w.step(&selesai).is_empty());
        assert_eq!(w.step(&selesai).len(), 1);
    }

    #[test]
    fn berkas_yang_masih_membesar_ditunggu() {
        let mut w = Watcher::default();
        w.reset(&files(&[]));
        assert!(w.step(&files(&[("a.zip", 10)])).is_empty());
        assert!(w.step(&files(&[("a.zip", 20)])).is_empty());
        assert_eq!(w.step(&files(&[("a.zip", 20)])).len(), 1);
    }
}
