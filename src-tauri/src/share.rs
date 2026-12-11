//! Kirim file ke HP: server kecil di laptop yang hanya hidup selama kode QR tampil.
//! Alamatnya memuat deretan acak, jadi hanya yang memindai kodenya yang bisa mengunduh,
//! dan hanya file yang dipilih yang bisa diambil.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// Server mati sendiri setelah ini, kalau-kalau lupa ditutup.
const LIFETIME: Duration = Duration::from_secs(10 * 60);

static CURRENT: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

struct Item {
    path: PathBuf,
    name: String,
    size: u64,
}

struct Shared {
    token: String,
    items: Vec<Item>,
}

#[derive(Serialize)]
pub struct ShareInfo {
    url: String,
    /// Kode QR berisi alamat di atas, sebagai gambar.
    qr: String,
    count: usize,
}

/// Alamat laptop ini di jaringan Wi-Fi. Tidak ada data yang dikirim saat mencarinya.
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").or_else(|_| socket.connect("192.168.1.1:80")).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

fn token() -> Result<String, String> {
    use windows::Security::Cryptography::CryptographicBuffer;
    (0..3)
        .map(|_| CryptographicBuffer::GenerateRandomNumber().map(|n| format!("{n:08x}")))
        .collect::<windows::core::Result<String>>()
        .map_err(|e| e.to_string())
}

fn qr_image(url: &str) -> Result<String, String> {
    use qrcode::render::svg;
    let svg = qrcode::QrCode::new(url.as_bytes())
        .map_err(|e| e.to_string())?
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .build();
    Ok(format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg)))
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "pdf" => "application/pdf",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "txt" => "text/plain; charset=utf-8",
        "zip" => "application/zip",
        "apk" => "application/vnd.android.package-archive",
        _ => "application/octet-stream",
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn size_text(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / (1u64 << 30) as f64),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / (1u64 << 20) as f64),
        b => format!("{} KB", b.div_ceil(1024)),
    }
}

/// Halaman di HP saat file yang dikirim lebih dari satu.
fn index_page(shared: &Shared) -> String {
    let rows: String = shared
        .items
        .iter()
        .enumerate()
        .map(|(i, f)| {
            format!(
                "<a href=\"/{}/{i}\"><b>{}</b><span>{}</span></a>",
                shared.token,
                escape_html(&f.name),
                size_text(f.size)
            )
        })
        .collect();
    format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\"><title>Cilukba</title>\
<style>body{{margin:0;padding:24px 16px;background:#111;color:#fff;font:16px system-ui}}h1{{font-size:20px}}\
a{{display:block;margin:10px 0;padding:14px 16px;border-radius:14px;background:#222;color:#fff;text-decoration:none;overflow-wrap:anywhere}}\
span{{display:block;margin-top:2px;font-size:13px;color:#999}}</style><h1>File dari Cilukba</h1>{rows}"
    )
}

enum Wanted {
    Index,
    File(usize),
}

fn route(target: &str, shared: &Shared) -> Option<Wanted> {
    let path = target.split('?').next()?;
    let rest = path.strip_prefix('/')?.strip_prefix(shared.token.as_str())?;
    match rest {
        "" | "/" if shared.items.len() == 1 => Some(Wanted::File(0)),
        "" | "/" => Some(Wanted::Index),
        _ => {
            let i: usize = rest.strip_prefix('/')?.parse().ok()?;
            (i < shared.items.len()).then_some(Wanted::File(i))
        }
    }
}

/// Layani satu permintaan. Mengembalikan nama file bila sebuah file terkirim utuh.
fn serve(stream: TcpStream, shared: &Shared) -> std::io::Result<Option<String>> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(60)))?;
    let mut reader = BufReader::new(stream.try_clone()?).take(16 * 1024);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }
    let mut out = stream;
    let mut words = first.split_whitespace();
    let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let head = method == "HEAD";
    let wanted = if method == "GET" || head { route(target, shared) } else { None };
    match wanted {
        None => {
            out.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
            Ok(None)
        }
        Some(Wanted::Index) => {
            let page = index_page(shared);
            write!(
                out,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                page.len()
            )?;
            if !head {
                out.write_all(page.as_bytes())?;
            }
            Ok(None)
        }
        Some(Wanted::File(i)) => {
            let item = &shared.items[i];
            let mut file = File::open(&item.path)?;
            let size = file.metadata()?.len();
            let plain: String = item
                .name
                .chars()
                .map(|c| if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' { c } else { '_' })
                .collect();
            write!(
                out,
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {size}\r\nContent-Disposition: attachment; filename=\"{plain}\"; filename*=UTF-8''{}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                content_type(&item.name),
                urlencoding::encode(&item.name)
            )?;
            if head {
                return Ok(None);
            }
            let sent = std::io::copy(&mut file, &mut out)?;
            Ok((sent == size).then(|| item.name.clone()))
        }
    }
}

fn run(listener: TcpListener, shared: Arc<Shared>, stop: Arc<AtomicBool>, sent: impl Fn(String) + Send + Clone + 'static) {
    let started = Instant::now();
    while !stop.load(Ordering::SeqCst) && started.elapsed() < LIFETIME {
        match listener.accept() {
            Ok((stream, _)) => {
                let (shared, sent) = (shared.clone(), sent.clone());
                std::thread::spawn(move || {
                    if let Ok(Some(name)) = serve(stream, &shared) {
                        sent(name);
                    }
                });
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

fn items(paths: &[String]) -> Result<Vec<Item>, String> {
    let mut list = Vec::new();
    for p in paths {
        let path = PathBuf::from(p);
        let meta = std::fs::metadata(&path).map_err(|_| "NOT_FOUND".to_string())?;
        if meta.is_file() {
            let name = path.file_name().ok_or("NOT_FOUND")?.to_string_lossy().into_owned();
            list.push(Item { path, name, size: meta.len() });
        }
    }
    if list.is_empty() {
        return Err("FOLDER".into());
    }
    Ok(list)
}

#[tauri::command]
pub fn share_stop() {
    if let Ok(mut current) = CURRENT.lock() {
        if let Some(stop) = current.take() {
            stop.store(true, Ordering::SeqCst);
        }
    }
}

#[tauri::command]
pub fn share_start(app: AppHandle, paths: Vec<String>) -> Result<ShareInfo, String> {
    let shared = Arc::new(Shared { items: items(&paths)?, token: token()? });
    let ip = lan_ip().ok_or("NO_NETWORK")?;
    let listener = TcpListener::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let url = format!("http://{ip}:{port}/{}", shared.token);
    let info = ShareInfo { qr: qr_image(&url)?, url, count: shared.items.len() };

    share_stop();
    let stop = Arc::new(AtomicBool::new(false));
    *CURRENT.lock().map_err(|_| "Gagal".to_string())? = Some(stop.clone());
    std::thread::spawn(move || {
        let handle = app.clone();
        run(listener, shared, stop.clone(), move |name| {
            let _ = handle.emit_to("main", "share-sent", name);
        });
        // Berakhir karena waktunya habis, bukan karena ditutup.
        if !stop.load(Ordering::SeqCst) {
            let _ = app.emit_to("main", "share-ended", ());
        }
    });
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(port: u16, path: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut out = Vec::new();
        s.read_to_end(&mut out).unwrap();
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn hanya_yang_tahu_alamatnya_bisa_mengunduh() {
        let dir = std::env::temp_dir().join(format!("cilukba-uji-kirim-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("satu.txt"), dir.join("dua é.txt"));
        std::fs::write(&a, "isi satu").unwrap();
        std::fs::write(&b, "isi dua").unwrap();
        let paths = [a.to_string_lossy().into_owned(), b.to_string_lossy().into_owned()];
        let key = token().unwrap();
        assert_eq!(key.len(), 24);

        let shared = Arc::new(Shared { items: items(&paths).unwrap(), token: key.clone() });
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let flag = stop.clone();
        let server = std::thread::spawn(move || run(listener, shared, flag, move |n| tx.send(n).unwrap()));

        assert!(get(port, "/").starts_with("HTTP/1.1 404"));
        assert!(get(port, "/salah/0").starts_with("HTTP/1.1 404"));
        assert!(get(port, &format!("/{key}/9")).starts_with("HTTP/1.1 404"));
        assert!(get(port, &format!("/{key}/../satu.txt")).starts_with("HTTP/1.1 404"));
        let list = get(port, &format!("/{key}"));
        assert!(list.contains("satu.txt") && list.contains("dua é.txt"), "{list}");
        let file = get(port, &format!("/{key}/1"));
        assert!(file.ends_with("isi dua") && file.contains("filename*=UTF-8''dua%20%C3%A9.txt"), "{file}");
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), "dua é.txt");

        stop.store(true, Ordering::SeqCst);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn kode_qr_menjadi_gambar() {
        assert!(qr_image("http://192.168.1.2:5000/abc").unwrap().starts_with("data:image/svg+xml;base64,"));
        assert!(matches!(items(&[std::env::temp_dir().to_string_lossy().into_owned()]), Err(e) if e == "FOLDER"));
    }
}
