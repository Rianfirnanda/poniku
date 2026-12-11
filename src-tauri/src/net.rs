//! Semua akses internet lewat Rust: lirik, cuaca, lokasi, kurs, kalender, dan Gemini.
use std::sync::OnceLock;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tauri::AppHandle;

use crate::secret;

const UA: &str = concat!(
    "Cilukba/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/Rianfirnanda/cilukba)"
);
const MAX_BODY: usize = 8 * 1024 * 1024;

fn client() -> &'static reqwest::Client {
    static C: OnceLock<reqwest::Client> = OnceLock::new();
    C.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(UA)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(45))
            .build()
            .expect("klien HTTP")
    })
}

#[derive(Serialize)]
pub struct HttpText {
    status: u16,
    body: String,
}

fn friendly(e: reqwest::Error) -> String {
    if e.is_timeout() {
        "Koneksi terlalu lama. Periksa internet Anda.".into()
    } else if e.is_connect() {
        "Tidak bisa terhubung. Periksa internet Anda.".into()
    } else {
        format!("Gagal terhubung: {e}")
    }
}

#[tauri::command]
pub async fn fetch_text(url: String) -> Result<HttpText, String> {
    let url = url.trim();
    let url = if let Some(rest) = url.strip_prefix("webcal://") {
        format!("https://{rest}")
    } else {
        url.to_string()
    };
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Alamat harus diawali https://".into());
    }
    let resp = client().get(&url).send().await.map_err(friendly)?;
    let status = resp.status().as_u16();
    let bytes = resp.bytes().await.map_err(friendly)?;
    if bytes.len() > MAX_BODY {
        return Err("Data terlalu besar".into());
    }
    Ok(HttpText {
        status,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

fn valid_model(m: &str) -> bool {
    !m.is_empty()
        && m.len() < 80
        && m.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.' || c == '_')
}

fn api_error(status: u16, v: &Value) -> String {
    let msg = v
        .pointer("/error/message")
        .and_then(|m| m.as_str())
        .unwrap_or("");
    match status {
        400 if msg.to_lowercase().contains("api key") => "KEY_INVALID".into(),
        401 | 403 => "KEY_INVALID".into(),
        404 => "MODEL_NOT_FOUND".into(),
        429 => "RATE_LIMIT".into(),
        _ => format!("HTTP {status}: {msg}"),
    }
}

#[tauri::command]
pub async fn gemini_generate(app: AppHandle, model: String, body: Value) -> Result<Value, String> {
    let key = secret::load_key(&app).ok_or("NO_KEY")?;
    generate(&key, &model, &body).await
}

/// Satu permintaan generateContent. Dipakai juga oleh perekam untuk mengubah suara jadi teks.
pub async fn generate(key: &str, model: &str, body: &Value) -> Result<Value, String> {
    if !valid_model(model) {
        return Err("MODEL_NOT_FOUND".into());
    }
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let resp = client()
        .post(url)
        .header("x-goog-api-key", key)
        .json(body)
        .send()
        .await
        .map_err(friendly)?;
    let status = resp.status().as_u16();
    let v: Value = resp.json().await.map_err(|e| format!("Jawaban tidak terbaca: {e}"))?;
    if (200..300).contains(&status) {
        Ok(v)
    } else {
        Err(api_error(status, &v))
    }
}

/// Daftar model Gemini yang bisa dipakai untuk menjawab (generateContent).
#[tauri::command]
pub async fn gemini_models(app: AppHandle) -> Result<Vec<String>, String> {
    let key = secret::load_key(&app).ok_or("NO_KEY")?;
    let resp = client()
        .get("https://generativelanguage.googleapis.com/v1beta/models?pageSize=200")
        .header("x-goog-api-key", key)
        .send()
        .await
        .map_err(friendly)?;
    let status = resp.status().as_u16();
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        return Err(api_error(status, &v));
    }
    let mut out = Vec::new();
    if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
        for m in arr {
            let can = m
                .get("supportedGenerationMethods")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().any(|x| x.as_str() == Some("generateContent")))
                .unwrap_or(false);
            if let (true, Some(name)) = (can, m.get("name").and_then(|n| n.as_str())) {
                out.push(name.trim_start_matches("models/").to_string());
            }
        }
    }
    Ok(out)
}
