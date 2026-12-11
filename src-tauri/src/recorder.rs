//! Perekam suara: mikrofon, suara laptop (rapat, video), atau keduanya.
//! Hasilnya berkas WAV di folder Musik\Cilukba. Bila diminta, ucapan dipotong
//! di setiap jeda lalu diubah menjadi teks selagi rekaman berjalan.
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, AUDCLNT_BUFFERFLAGS_SILENT,
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
};
use windows::Win32::System::Com::{CoTaskMemFree, CLSCTX_ALL};
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::{audio, secret, transcribe};

const RATE: u32 = 48_000;
/// Jeda kecil supaya data dari kedua sumber sempat tiba sebelum dicampur.
const LAG: u64 = RATE as u64 / 5;

#[derive(Default)]
pub struct RecorderState(Mutex<Option<Active>>);

struct Active {
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    samples: Arc<AtomicU64>,
    thread: std::thread::JoinHandle<()>,
    path: PathBuf,
    source: String,
    transcribe: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecInfo {
    path: String,
    source: String,
    transcribe: bool,
    paused: bool,
    seconds: f64,
    /// Teks otomatis diminta tetapi kunci Gemini belum diisi.
    no_key: bool,
}

#[derive(Serialize)]
pub struct RecDone {
    path: String,
    seconds: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecFile {
    path: String,
    name: String,
    seconds: f64,
    modified: u64,
    has_text: bool,
    has_summary: bool,
}

#[derive(Serialize, Clone)]
struct Meter {
    level: f32,
    seconds: f64,
}

#[derive(Serialize, Clone)]
struct Text {
    path: String,
    text: String,
}

/* ---------- Pengolahan suara ---------- */

/// Ubah laju sampel dengan interpolasi lurus, tetap mulus antar potongan.
struct Resampler {
    step: f64,
    /// Posisi baca; 0 = sampel terakhir potongan sebelumnya.
    pos: f64,
    last: f32,
}

impl Resampler {
    fn new(from: u32, to: u32) -> Self {
        Self { step: f64::from(from) / f64::from(to), pos: 1.0, last: 0.0 }
    }

    fn push(&mut self, input: &[f32], out: &mut VecDeque<f32>) {
        let Some(&end) = input.last() else { return };
        let n = input.len();
        let at = |i: usize| if i == 0 { self.last } else { input[i - 1] };
        while self.pos < n as f64 {
            let i = self.pos as usize;
            let frac = (self.pos - i as f64) as f32;
            out.push_back(at(i) + (at(i + 1) - at(i)) * frac);
            self.pos += self.step;
        }
        self.pos -= n as f64;
        self.last = end;
    }
}

/// 48 kHz menjadi 16 kHz (rata-rata tiap tiga sampel), cukup untuk ucapan.
#[derive(Default)]
struct Downsampler {
    rest: Vec<f32>,
}

impl Downsampler {
    fn push(&mut self, input: &[f32]) -> Vec<f32> {
        self.rest.extend_from_slice(input);
        let full = self.rest.len() / 3 * 3;
        let out = self.rest[..full].chunks(3).map(|c| (c[0] + c[1] + c[2]) / 3.0).collect();
        self.rest.drain(..full);
        out
    }
}

const FRAME: usize = 480; // 30 ms pada 16 kHz
const PRE_ROLL: usize = 10; // 300 ms sebelum ucapan ikut disertakan
const END_PAUSE: usize = 23; // jeda sekitar 0,7 detik menutup satu kalimat
const MIN_VOICE: usize = 8; // bunyi sangat pendek diabaikan
const SOFT_LIMIT: usize = 16_000 * 9; // kalimat panjang dipotong di jeda kecil
const HARD_LIMIT: usize = 16_000 * 15;

/// Memotong suara menjadi kalimat berdasarkan jeda.
#[derive(Default)]
struct Segmenter {
    partial: Vec<f32>,
    pre: VecDeque<Vec<f32>>,
    sentence: Vec<f32>,
    voiced: usize,
    quiet: usize,
    speaking: bool,
    /// Kekerasan beberapa detik terakhir, untuk mengenali bising latar.
    recent: VecDeque<f32>,
}

impl Segmenter {
    fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        self.partial.extend_from_slice(samples);
        let mut done = Vec::new();
        while self.partial.len() >= FRAME {
            let frame: Vec<f32> = self.partial.drain(..FRAME).collect();
            if let Some(s) = self.frame(frame) {
                done.push(s);
            }
        }
        done
    }

    fn frame(&mut self, frame: Vec<f32>) -> Option<Vec<f32>> {
        let rms = (frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32).sqrt();
        self.recent.push_back(rms);
        if self.recent.len() > 100 {
            self.recent.pop_front();
        }
        let floor = self.recent.iter().copied().fold(f32::MAX, f32::min);
        // Batas atas supaya ucapan tanpa jeda tidak dianggap bising.
        let voice = rms > (floor * 3.0).clamp(0.006, 0.04);

        if !self.speaking {
            if voice {
                self.speaking = true;
                self.sentence = self.pre.drain(..).flatten().collect();
                self.sentence.extend(frame);
                self.voiced = 1;
                self.quiet = 0;
            } else {
                self.pre.push_back(frame);
                if self.pre.len() > PRE_ROLL {
                    self.pre.pop_front();
                }
            }
            return None;
        }

        self.sentence.extend(frame);
        if voice {
            self.voiced += 1;
            self.quiet = 0;
        } else {
            self.quiet += 1;
        }
        let end = self.quiet >= END_PAUSE
            || (self.sentence.len() >= SOFT_LIMIT && self.quiet >= 7)
            || self.sentence.len() >= HARD_LIMIT;
        if end {
            self.flush()
        } else {
            None
        }
    }

    fn flush(&mut self) -> Option<Vec<f32>> {
        let sentence = std::mem::take(&mut self.sentence);
        let enough = self.speaking && self.voiced >= MIN_VOICE;
        self.speaking = false;
        self.voiced = 0;
        self.quiet = 0;
        enough.then_some(sentence)
    }
}

/* ---------- Tangkapan suara (WASAPI) ---------- */

#[derive(Clone, Copy)]
enum SampleKind {
    F32,
    I16,
    I32,
}

fn describe(e: windows::core::Error) -> String {
    if e.code().0 as u32 == 0x8007_0005 {
        "MIC_DENIED".into()
    } else {
        e.message()
    }
}

struct Capture {
    client: IAudioClient,
    reader: IAudioCaptureClient,
    channels: usize,
    kind: SampleKind,
    resampler: Resampler,
    queue: VecDeque<f32>,
}

impl Capture {
    /// `loopback` merekam apa yang keluar dari speaker.
    fn open(loopback: bool) -> Result<Self, String> {
        let flow = if loopback { eRender } else { eCapture };
        let device = audio::default_device(flow, eConsole)
            .map_err(|_| if loopback { "NO_SPEAKER" } else { "NO_MIC" }.to_string())?;
        unsafe {
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(describe)?;
            let format = client.GetMixFormat().map_err(describe)?;
            let f: WAVEFORMATEX = std::ptr::read_unaligned(format);
            let (tag, bits, rate, channels) = (f.wFormatTag, f.wBitsPerSample, f.nSamplesPerSec, f.nChannels);
            let float = tag == 3
                || (tag == 0xFFFE && {
                    let ext: WAVEFORMATEXTENSIBLE = std::ptr::read_unaligned(format as *const _);
                    let sub = ext.SubFormat;
                    sub.data1 == 3
                });
            let kind = match (float, bits) {
                (true, 32) => Some(SampleKind::F32),
                (false, 16) => Some(SampleKind::I16),
                (false, 32) => Some(SampleKind::I32),
                _ => None,
            };
            let flags = if loopback { AUDCLNT_STREAMFLAGS_LOOPBACK } else { 0 };
            let ready = client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 20_000_000, 0, format, None);
            CoTaskMemFree(Some(format as *const core::ffi::c_void));
            let kind = kind.ok_or("Format suara tidak didukung")?;
            ready.map_err(describe)?;
            let reader: IAudioCaptureClient = client.GetService().map_err(describe)?;
            client.Start().map_err(describe)?;
            Ok(Self {
                client,
                reader,
                channels: channels.max(1) as usize,
                kind,
                resampler: Resampler::new(rate, RATE),
                queue: VecDeque::new(),
            })
        }
    }

    /// Ambil semua suara yang sudah masuk, jadikan mono 48 kHz.
    fn pull(&mut self) -> windows::core::Result<()> {
        loop {
            if unsafe { self.reader.GetNextPacketSize()? } == 0 {
                return Ok(());
            }
            let mut data: *mut u8 = std::ptr::null_mut();
            let (mut frames, mut flags) = (0u32, 0u32);
            unsafe { self.reader.GetBuffer(&mut data, &mut frames, &mut flags, None, None)? };
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null();
            let mono: Vec<f32> = if silent {
                vec![0.0; frames as usize]
            } else {
                let ch = self.channels;
                let kind = self.kind;
                let sample = |i: usize| unsafe {
                    match kind {
                        SampleKind::F32 => std::ptr::read_unaligned((data as *const f32).add(i)),
                        SampleKind::I16 => f32::from(std::ptr::read_unaligned((data as *const i16).add(i))) / 32768.0,
                        SampleKind::I32 => std::ptr::read_unaligned((data as *const i32).add(i)) as f32 / 2_147_483_648.0,
                    }
                };
                (0..frames as usize)
                    .map(|f| (0..ch).map(|c| sample(f * ch + c)).sum::<f32>() / ch as f32)
                    .collect()
            };
            unsafe { self.reader.ReleaseBuffer(frames)? };
            self.resampler.push(&mono, &mut self.queue);
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

/// Campur `n` sampel dari semua sumber. Sumber yang sedang hening diisi kosong
/// (suara laptop tidak mengirim apa pun saat tidak ada yang diputar).
fn mix(inputs: &mut [Capture], n: usize) -> Vec<f32> {
    let mut out = vec![0f32; n];
    for c in inputs {
        let take = n.min(c.queue.len());
        for (o, s) in out.iter_mut().zip(c.queue.drain(..take)) {
            *o += s;
        }
        // Sumber yang jamnya sedikit lebih cepat jangan sampai makin tertinggal.
        if c.queue.len() > RATE as usize {
            let extra = c.queue.len() - RATE as usize / 4;
            c.queue.drain(..extra);
        }
    }
    for o in &mut out {
        *o = o.clamp(-1.0, 1.0);
    }
    out
}

/* ---------- Berkas ---------- */

struct Wav {
    file: BufWriter<File>,
    bytes: u32,
}

impl Wav {
    fn create(path: &Path) -> std::io::Result<Self> {
        let mut file = BufWriter::new(File::create(path)?);
        file.write_all(&transcribe::wav_header(RATE, 0))?;
        Ok(Self { file, bytes: 0 })
    }

    fn write(&mut self, samples: &[f32]) -> std::io::Result<()> {
        for s in samples {
            self.file.write_all(&transcribe::to_i16(*s).to_le_bytes())?;
        }
        self.bytes = self.bytes.saturating_add(samples.len() as u32 * 2);
        Ok(())
    }

    /// Tulis ulang ukuran di kepala berkas, supaya rekaman tetap bisa diputar
    /// walaupun aplikasi tertutup mendadak.
    fn save(&mut self) -> std::io::Result<()> {
        self.file.flush()?;
        let f = self.file.get_mut();
        f.seek(SeekFrom::Start(0))?;
        f.write_all(&transcribe::wav_header(RATE, self.bytes))?;
        f.seek(SeekFrom::End(0))?;
        Ok(())
    }
}

fn folder(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .audio_dir()
        .map_err(|_| "Folder Musik tidak ditemukan".to_string())?
        .join("Cilukba");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn new_name() -> String {
    let t = unsafe { GetLocalTime() };
    format!(
        "Rekaman {:04}-{:02}-{:02} {:02}.{:02}.{:02}.wav",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

/* ---------- Teks otomatis ---------- */

fn text_worker(app: AppHandle, key: String, language: String, wav: PathBuf, rx: mpsc::Receiver<Vec<f32>>) {
    std::thread::spawn(move || {
        let path = wav.to_string_lossy().into_owned();
        let txt = wav.with_extension("txt");
        for sentence in rx {
            let _ = app.emit_to("main", "rec-busy", true);
            match tauri::async_runtime::block_on(transcribe::transcribe(&key, &sentence, &language)) {
                Ok(text) if !text.is_empty() => {
                    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&txt) {
                        let _ = writeln!(f, "{text}");
                    }
                    let _ = app.emit_to("main", "rec-text", Text { path: path.clone(), text });
                }
                Ok(_) => {}
                Err(e) => {
                    let _ = app.emit_to("main", "rec-error", e);
                }
            }
            let _ = app.emit_to("main", "rec-busy", false);
        }
        // Semua kalimat sudah ditulis: teksnya siap dirangkum.
        let _ = app.emit_to("main", "rec-text-done", path);
    });
}

/* ---------- Jalannya rekaman ---------- */

struct Session {
    source: String,
    path: PathBuf,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    samples: Arc<AtomicU64>,
    sentences: Option<mpsc::Sender<Vec<f32>>>,
}

fn record(app: AppHandle, s: Session, ready: mpsc::Sender<Result<(), String>>) {
    audio::com_init();
    let opened = (|| -> Result<(Vec<Capture>, Wav), String> {
        let mut inputs = Vec::new();
        if s.source != "system" {
            inputs.push(Capture::open(false)?);
        }
        if s.source != "mic" {
            inputs.push(Capture::open(true)?);
        }
        let wav = Wav::create(&s.path).map_err(|e| e.to_string())?;
        Ok((inputs, wav))
    })();
    let (mut inputs, mut wav) = match opened {
        Ok(v) => {
            let _ = ready.send(Ok(()));
            v
        }
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };

    let mut down = Downsampler::default();
    let mut segmenter = Segmenter::default();
    let mut active = Duration::ZERO;
    let mut last = Instant::now();
    let mut total = 0u64;
    let (mut energy, mut count) = (0f64, 0usize);
    let mut meter = Instant::now();
    let mut saved = Instant::now();
    let mut failed: Option<String> = None;
    loop {
        let stopping = s.stop.load(Ordering::SeqCst);
        if !stopping {
            std::thread::sleep(Duration::from_millis(20));
        }
        let now = Instant::now();
        for c in &mut inputs {
            if let Err(e) = c.pull() {
                failed = Some(describe(e));
            }
        }
        if s.paused.load(Ordering::SeqCst) {
            for c in &mut inputs {
                c.queue.clear();
            }
        } else {
            // Dibatasi supaya waktu laptop tertidur tidak ditulis sebagai hening berjam-jam.
            active += (now - last).min(Duration::from_secs(2));
        }
        last = now;

        let target = (active.as_secs_f64() * f64::from(RATE)) as u64;
        // Saat berhenti, sisa suara ikut ditulis tanpa menunggu jeda.
        let lag = if stopping { 0 } else { LAG };
        let due = target.saturating_sub(total + lag).min(u64::from(RATE) * 2) as usize;
        if due > 0 {
            let chunk = mix(&mut inputs, due);
            if let Err(e) = wav.write(&chunk) {
                failed = Some(e.to_string());
            }
            total += due as u64;
            s.samples.store(total, Ordering::SeqCst);
            energy += chunk.iter().map(|v| f64::from(*v) * f64::from(*v)).sum::<f64>();
            count += chunk.len();
            if let Some(tx) = &s.sentences {
                for sentence in segmenter.push(&down.push(&chunk)) {
                    let _ = tx.send(sentence);
                }
            }
        }
        if meter.elapsed() >= Duration::from_millis(100) {
            let rms = if count > 0 { (energy / count as f64).sqrt() } else { 0.0 };
            let _ = app.emit_to(
                "main",
                "rec-level",
                Meter { level: (rms * 7.0).min(1.0) as f32, seconds: total as f64 / f64::from(RATE) },
            );
            (energy, count) = (0.0, 0);
            meter = Instant::now();
        }
        if saved.elapsed() > Duration::from_secs(5) {
            let _ = wav.save();
            saved = Instant::now();
        }
        if stopping || failed.is_some() {
            break;
        }
    }
    let _ = wav.save();
    if let (Some(tx), Some(sentence)) = (&s.sentences, segmenter.flush()) {
        let _ = tx.send(sentence);
    }
    if let Some(e) = failed {
        let _ = app.emit_to("main", "rec-failed", e);
    }
}

fn start(app: AppHandle, source: String, want_text: bool, language: String) -> Result<RecInfo, String> {
    let state = app.state::<RecorderState>();
    let mut slot = state.0.lock().map_err(|_| "Perekam bermasalah".to_string())?;
    if slot.is_some() {
        return Err("BUSY".into());
    }
    let path = folder(&app)?.join(new_name());
    let key = if want_text { secret::load_key(&app) } else { None };
    let no_key = want_text && key.is_none();
    let sentences = key.map(|k| {
        let (tx, rx) = mpsc::channel();
        text_worker(app.clone(), k, language, path.clone(), rx);
        tx
    });
    let transcribing = sentences.is_some();
    let stop = Arc::new(AtomicBool::new(false));
    let paused = Arc::new(AtomicBool::new(false));
    let samples = Arc::new(AtomicU64::new(0));
    let session = Session {
        source: source.clone(),
        path: path.clone(),
        stop: stop.clone(),
        paused: paused.clone(),
        samples: samples.clone(),
        sentences,
    };
    let (ready_tx, ready_rx) = mpsc::channel();
    let handle = app.clone();
    let thread = std::thread::spawn(move || record(handle, session, ready_tx));
    match ready_rx.recv_timeout(Duration::from_secs(8)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return Err(e),
        Err(_) => {
            stop.store(true, Ordering::SeqCst);
            return Err("Perangkat suara tidak merespons".into());
        }
    }
    let info = RecInfo {
        path: path.to_string_lossy().into_owned(),
        source: source.clone(),
        transcribe: transcribing,
        paused: false,
        seconds: 0.0,
        no_key,
    };
    *slot = Some(Active { stop, paused, samples, thread, path, source, transcribe: transcribing });
    Ok(info)
}

/// Hentikan rekaman bila ada, dan tunggu berkasnya selesai ditulis.
pub fn stop(app: &AppHandle) -> Option<RecDone> {
    let active = app.state::<RecorderState>().0.lock().ok()?.take()?;
    active.stop.store(true, Ordering::SeqCst);
    let _ = active.thread.join();
    Some(RecDone {
        path: active.path.to_string_lossy().into_owned(),
        seconds: active.samples.load(Ordering::SeqCst) as f64 / f64::from(RATE),
    })
}

#[tauri::command]
pub async fn rec_start(app: AppHandle, source: String, transcribe: bool, language: String) -> Result<RecInfo, String> {
    if !["mic", "system", "both"].contains(&source.as_str()) {
        return Err("sumber tidak dikenal".into());
    }
    tauri::async_runtime::spawn_blocking(move || start(app, source, transcribe, language))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn rec_stop(app: AppHandle) -> Result<RecDone, String> {
    tauri::async_runtime::spawn_blocking(move || stop(&app).ok_or_else(|| "NOT_RECORDING".to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn rec_pause(app: AppHandle, paused: bool) {
    if let Ok(slot) = app.state::<RecorderState>().0.lock() {
        if let Some(a) = slot.as_ref() {
            a.paused.store(paused, Ordering::SeqCst);
        }
    }
}

#[tauri::command]
pub fn rec_status(app: AppHandle) -> Option<RecInfo> {
    let state = app.state::<RecorderState>();
    let slot = state.0.lock().ok()?;
    slot.as_ref().map(|a| RecInfo {
        path: a.path.to_string_lossy().into_owned(),
        source: a.source.clone(),
        transcribe: a.transcribe,
        paused: a.paused.load(Ordering::SeqCst),
        seconds: a.samples.load(Ordering::SeqCst) as f64 / f64::from(RATE),
        no_key: false,
    })
}

#[tauri::command]
pub fn rec_list(app: AppHandle) -> Vec<RecFile> {
    let Ok(dir) = folder(&app) else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut list: Vec<RecFile> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if !path.extension().is_some_and(|x| x.eq_ignore_ascii_case("wav")) {
                return None;
            }
            let m = e.metadata().ok()?;
            let modified = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
            Some(RecFile {
                name: path.file_stem()?.to_string_lossy().into_owned(),
                seconds: m.len().saturating_sub(44) as f64 / f64::from(RATE * 2),
                modified,
                has_text: path.with_extension("txt").exists(),
                has_summary: summary_path(&path).exists(),
                path: path.to_string_lossy().into_owned(),
            })
        })
        .collect();
    list.sort_by(|a, b| b.modified.cmp(&a.modified));
    list.truncate(20);
    list
}

/// Hanya berkas rekaman di dalam folder rekaman yang boleh dibaca atau ditemani berkas lain.
fn recording(app: &AppHandle, path: String) -> Result<PathBuf, String> {
    let dir = folder(app)?;
    let wav = PathBuf::from(path);
    if wav.parent() != Some(dir.as_path()) || !wav.extension().is_some_and(|x| x.eq_ignore_ascii_case("wav")) {
        return Err("NOT_FOUND".into());
    }
    Ok(wav)
}

/// "Rekaman ... .wav" dirangkum ke "Rekaman ... - rangkuman.txt".
fn summary_path(wav: &Path) -> PathBuf {
    let stem = wav.file_stem().unwrap_or_default().to_string_lossy();
    wav.with_file_name(format!("{stem} - rangkuman.txt"))
}

/// Teks hasil rekaman.
#[tauri::command]
pub fn rec_text(app: AppHandle, path: String) -> Result<String, String> {
    let wav = recording(&app, path)?;
    std::fs::read_to_string(wav.with_extension("txt")).map_err(|_| "NOT_FOUND".into())
}

#[tauri::command]
pub fn rec_summary(app: AppHandle, path: String) -> Result<String, String> {
    let wav = recording(&app, path)?;
    std::fs::read_to_string(summary_path(&wav)).map_err(|_| "NOT_FOUND".into())
}

#[tauri::command]
pub fn rec_save_summary(app: AppHandle, path: String, text: String) -> Result<(), String> {
    let wav = recording(&app, path)?;
    std::fs::write(summary_path(&wav), text).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn rec_folder(app: AppHandle) -> Result<(), String> {
    let dir = folder(&app)?;
    std::process::Command::new("explorer.exe")
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ubah_laju_tetap_mulus_antar_potongan() {
        let mut r = Resampler::new(48_000, 48_000);
        let mut out = VecDeque::new();
        r.push(&[1.0, 2.0, 3.0], &mut out);
        r.push(&[4.0, 5.0], &mut out);
        assert_eq!(out.into_iter().collect::<Vec<_>>(), vec![1.0, 2.0, 3.0, 4.0]);

        let mut r = Resampler::new(44_100, 48_000);
        let mut out = VecDeque::new();
        for _ in 0..100 {
            r.push(&vec![0.5; 441], &mut out);
        }
        // Satu detik masukan menjadi kira-kira satu detik keluaran.
        assert!((out.len() as i64 - 48_000).abs() < 5, "{}", out.len());
    }

    #[test]
    fn tiga_sampel_menjadi_satu() {
        let mut d = Downsampler::default();
        assert_eq!(d.push(&[0.3, 0.3, 0.3, 0.6]), vec![0.3]);
        assert_eq!(d.push(&[0.6, 0.6]), vec![0.6]);
    }

    fn tone(seconds: f32, level: f32) -> Vec<f32> {
        (0..(16_000.0 * seconds) as usize).map(|i| (i as f32 * 0.2).sin() * level).collect()
    }

    #[test]
    fn hening_tidak_menghasilkan_kalimat() {
        let mut s = Segmenter::default();
        assert!(s.push(&tone(5.0, 0.001)).is_empty());
        assert!(s.flush().is_none());
    }

    #[test]
    fn ucapan_dipotong_di_jeda() {
        let mut s = Segmenter::default();
        let mut audio = tone(1.0, 0.001);
        audio.extend(tone(1.5, 0.2));
        audio.extend(tone(1.5, 0.001));
        audio.extend(tone(1.0, 0.2));
        audio.extend(tone(1.5, 0.001));
        let parts = s.push(&audio);
        assert_eq!(parts.len(), 2);
        let seconds = parts[0].len() as f32 / 16_000.0;
        assert!((2.0..3.0).contains(&seconds), "{seconds}");
    }

    #[test]
    fn ucapan_panjang_dipotong_paling_lama_lima_belas_detik() {
        let mut s = Segmenter::default();
        s.push(&tone(1.0, 0.001));
        let parts = s.push(&tone(32.0, 0.2));
        assert!(parts.len() >= 2);
        assert!(parts.iter().all(|p| p.len() <= HARD_LIMIT + FRAME));
    }

    /// Uji manual: rekam suara laptop 3 detik sambil memutar bunyi, tanpa menyimpan apa pun.
    #[test]
    #[ignore]
    fn merekam_suara_laptop() {
        audio::com_init();
        let mut input = vec![Capture::open(true).expect("loopback")];
        let player = std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(500));
            let _ = std::process::Command::new("powershell")
                .args(["-NoProfile", "-Command", "(New-Object Media.SoundPlayer 'C:\\Windows\\Media\\Windows Notify.wav').PlaySync()"])
                .status();
        });
        let start = Instant::now();
        let mut total = Vec::new();
        while start.elapsed() < Duration::from_secs(4) {
            std::thread::sleep(Duration::from_millis(20));
            input[0].pull().unwrap();
            let n = input[0].queue.len();
            total.extend(mix(&mut input, n));
        }
        player.join().unwrap();
        let peak = total.iter().fold(0f32, |m, v| m.max(v.abs()));
        println!("{:.1} detik suara, puncak {peak:.3}", total.len() as f32 / RATE as f32);
        assert!(!total.is_empty(), "tidak ada suara yang masuk");
    }

    /// Uji manual: ubah ucapan buatan komputer menjadi teks memakai kunci Gemini yang tersimpan.
    /// CILUKBA_WAV = berkas WAV 16 kHz mono 16 bit.
    #[test]
    #[ignore]
    fn ucapan_menjadi_teks() {
        let wav = std::fs::read(std::env::var("CILUKBA_WAV").expect("CILUKBA_WAV")).unwrap();
        let data = wav.windows(4).position(|w| w == b"data").unwrap() + 8;
        let samples: Vec<f32> =
            wav[data..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
        let key_file = PathBuf::from(std::env::var("APPDATA").unwrap()).join("com.poniku.app").join("gemini.key");
        let key = secret::load_key_file(&key_file).expect("kunci Gemini");
        let mut s = Segmenter::default();
        let mut parts = s.push(&samples);
        parts.extend(s.flush());
        println!("{} kalimat terpotong", parts.len());
        let mut text = Vec::new();
        for p in &parts {
            text.push(tauri::async_runtime::block_on(transcribe::transcribe(&key, p, "auto")).unwrap());
        }
        let text = text.join(" ");
        println!("teks: {text}");
        assert!(text.to_lowercase().contains("test"), "{text}");
    }
}
