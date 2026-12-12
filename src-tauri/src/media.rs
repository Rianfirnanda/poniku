//! Membaca dan mengendalikan musik yang sedang diputar lewat kontrol media Windows (SMTC).
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager as _, State};
use windows::core::HSTRING;
use windows::Foundation::TimeSpan;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

pub enum Cmd {
    PlayPause,
    Next,
    Prev,
    Seek(i64),
}

#[derive(Default)]
pub struct MediaCtl {
    tx: Mutex<Option<Sender<Cmd>>>,
    last: Mutex<MediaInfo>,
    thumb: Mutex<Option<Thumb>>,
}

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaSnapshot {
    info: MediaInfo,
    thumb: Option<Thumb>,
}

#[tauri::command]
pub fn media_state(state: State<MediaCtl>) -> MediaSnapshot {
    MediaSnapshot {
        info: state.last.lock().map(|g| g.clone()).unwrap_or_default(),
        thumb: state.thumb.lock().ok().and_then(|g| g.clone()),
    }
}

#[derive(Serialize, Clone, PartialEq, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub present: bool,
    pub key: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app: String,
    pub playing: bool,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub updated_ms: i64,
    pub can_next: bool,
    pub can_prev: bool,
    pub can_seek: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Thumb {
    key: String,
    src: String,
}

#[tauri::command]
pub fn media_cmd(state: State<MediaCtl>, action: String, position_ms: Option<i64>) -> Result<(), String> {
    let cmd = match action.as_str() {
        "toggle" => Cmd::PlayPause,
        "next" => Cmd::Next,
        "prev" => Cmd::Prev,
        "seek" => Cmd::Seek(position_ms.unwrap_or(0).max(0)),
        _ => return Err("aksi tidak dikenal".into()),
    };
    let guard = state.tx.lock().map_err(|e| e.to_string())?;
    guard
        .as_ref()
        .ok_or("kontrol media belum siap")?
        .send(cmd)
        .map_err(|e| e.to_string())
}

pub fn start(app: AppHandle) {
    let (tx, rx) = channel();
    if let Ok(mut g) = app.state::<MediaCtl>().tx.lock() {
        *g = Some(tx);
    }
    std::thread::spawn(move || {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
        run(app, rx);
    });
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn ts_ms(t: TimeSpan) -> i64 {
    t.Duration / 10_000
}

/// Nama aplikasi yang lebih ramah dari AppUserModelId.
fn pretty_app(id: &str) -> String {
    let l = id.to_lowercase();
    let known = [
        ("spotify", "Spotify"),
        ("msedge", "Microsoft Edge"),
        ("chrome", "Google Chrome"),
        ("firefox", "Firefox"),
        ("brave", "Brave"),
        ("opera", "Opera"),
        ("zunemusic", "Media Player"),
        ("zunevideo", "Film & TV"),
        ("vlc", "VLC"),
        ("applemusic", "Apple Music"),
        ("itunes", "iTunes"),
        ("tidal", "TIDAL"),
        ("deezer", "Deezer"),
        ("youtube", "YouTube Music"),
        ("foobar", "foobar2000"),
        ("musicbee", "MusicBee"),
        ("aimp", "AIMP"),
        ("whatsapp", "WhatsApp"),
        ("telegram", "Telegram"),
    ];
    for (k, v) in known {
        if l.contains(k) {
            return v.to_string();
        }
    }
    let base = id.split('!').next().unwrap_or(id);
    let base = base.rsplit('\\').next().unwrap_or(base);
    let base = base.trim_end_matches(".exe").trim_end_matches(".EXE");
    let base = base.split('_').next().unwrap_or(base);
    let base = base.rsplit('.').next().unwrap_or(base);
    if base.is_empty() { "Pemutar".into() } else { base.to_string() }
}

fn pick_session(mgr: &Manager) -> Option<Session> {
    if let Ok(list) = mgr.GetSessions() {
        if let Ok(n) = list.Size() {
            for i in 0..n {
                if let Ok(s) = list.GetAt(i) {
                    let playing = s
                        .GetPlaybackInfo()
                        .and_then(|p| p.PlaybackStatus())
                        .map(|st| st == Status::Playing)
                        .unwrap_or(false);
                    if playing {
                        return Some(s);
                    }
                }
            }
        }
    }
    mgr.GetCurrentSession().ok()
}

fn read_info(s: &Session) -> windows::core::Result<MediaInfo> {
    let props = s.TryGetMediaPropertiesAsync()?.get()?;
    let pb = s.GetPlaybackInfo()?;
    let tl = s.GetTimelineProperties()?;
    let controls = pb.Controls()?;
    let app_id = s.SourceAppUserModelId().unwrap_or_default().to_string();
    let title = props.Title().unwrap_or_default().to_string();
    let artist = props.Artist().unwrap_or_default().to_string();
    let album = props.AlbumTitle().unwrap_or_default().to_string();
    let start = ts_ms(tl.StartTime()?);
    let end = ts_ms(tl.EndTime()?);
    let pos = ts_ms(tl.Position()?);
    let updated = tl.LastUpdatedTime()?.UniversalTime;
    let updated_ms = if updated > 0 {
        (updated - 116_444_736_000_000_000) / 10_000
    } else {
        now_ms()
    };
    Ok(MediaInfo {
        present: !title.is_empty(),
        key: format!("{app_id}|{title}|{artist}"),
        title,
        artist,
        album,
        app: pretty_app(&app_id),
        playing: pb.PlaybackStatus()? == Status::Playing,
        position_ms: (pos - start).max(0),
        duration_ms: (end - start).max(0),
        updated_ms,
        can_next: controls.IsNextEnabled().unwrap_or(false),
        can_prev: controls.IsPreviousEnabled().unwrap_or(false),
        can_seek: controls.IsPlaybackPositionEnabled().unwrap_or(false),
    })
}

fn read_thumb(s: &Session) -> windows::core::Result<Option<String>> {
    let props = s.TryGetMediaPropertiesAsync()?.get()?;
    let Ok(thumb) = props.Thumbnail() else { return Ok(None) };
    let stream = thumb.OpenReadAsync()?.get()?;
    let size = stream.Size()? as u32;
    if size == 0 || size > 8_000_000 {
        return Ok(None);
    }
    let ctype = stream.ContentType().unwrap_or(HSTRING::from("image/png")).to_string();
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let loaded = reader.LoadAsync(size)?.get()?;
    let mut buf = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut buf)?;
    let ctype = if ctype.starts_with("image/") { ctype } else { "image/png".into() };
    Ok(Some(format!(
        "data:{ctype};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&buf)
    )))
}

fn run(app: AppHandle, rx: Receiver<Cmd>) {
    let mgr = loop {
        match Manager::RequestAsync().and_then(|op| op.get()) {
            Ok(m) => break m,
            Err(e) => {
                eprintln!("[cilukba:media] manager gagal: {e:?}");
                std::thread::sleep(Duration::from_secs(5))
            }
        }
    };
    let mut last_err = String::new();
    let mut last = MediaInfo::default();
    let mut emitted_once = false;
    let mut thumb_key = String::new();
    let mut thumb_tries = 0u8;
    let mut next_thumb_try = Instant::now();

    loop {
        match rx.recv_timeout(crate::eco::stretch(Duration::from_millis(600))) {
            Ok(cmd) => {
                if let Some(s) = pick_session(&mgr) {
                    let _ = match cmd {
                        Cmd::PlayPause => s.TryTogglePlayPauseAsync().and_then(|o| o.get()),
                        Cmd::Next => s.TrySkipNextAsync().and_then(|o| o.get()),
                        Cmd::Prev => s.TrySkipPreviousAsync().and_then(|o| o.get()),
                        Cmd::Seek(ms) => {
                            let start = s
                                .GetTimelineProperties()
                                .and_then(|t| t.StartTime())
                                .map(|t| t.Duration)
                                .unwrap_or(0);
                            s.TryChangePlaybackPositionAsync(start + ms * 10_000)
                                .and_then(|o| o.get())
                        }
                    };
                }
                std::thread::sleep(Duration::from_millis(150));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }

        let session = pick_session(&mgr);
        let info = match session.as_ref().map(read_info) {
            Some(Ok(i)) => i,
            Some(Err(e)) => {
                let msg = format!("{e:?}");
                if msg != last_err {
                    eprintln!("[cilukba:media] gagal membaca sesi: {msg}");
                    last_err = msg;
                }
                MediaInfo::default()
            }
            None => MediaInfo::default(),
        };

        if info != last || !emitted_once {
            if cfg!(debug_assertions) {
                let n = mgr.GetSessions().and_then(|l| l.Size()).unwrap_or(0);
                eprintln!("[cilukba:media] sesi={n} ada={} judul={:?} main={}", info.present, info.title, info.playing);
            }
            if let Ok(mut g) = app.state::<MediaCtl>().last.lock() {
                *g = info.clone();
            }
            let _ = app.emit("media", &info);
            emitted_once = true;
        }

        if info.present && info.key != thumb_key {
            thumb_key = info.key.clone();
            thumb_tries = 0;
            next_thumb_try = Instant::now() + Duration::from_millis(450);
            if let Ok(mut g) = app.state::<MediaCtl>().thumb.lock() {
                *g = None;
            }
        }
        if info.present && thumb_tries < 4 && Instant::now() >= next_thumb_try {
            if let Some(s) = session.as_ref() {
                thumb_tries += 1;
                match read_thumb(s) {
                    Ok(Some(src)) => {
                        let t = Thumb { key: info.key.clone(), src };
                        if let Ok(mut g) = app.state::<MediaCtl>().thumb.lock() {
                            *g = Some(t.clone());
                        }
                        let _ = app.emit("media-thumb", t);
                        thumb_tries = 4;
                    }
                    _ => next_thumb_try = Instant::now() + Duration::from_millis(1200),
                }
            }
        }
        last = info;
    }
}
