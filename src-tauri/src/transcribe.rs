//! Mengubah potongan suara menjadi teks dengan Gemini (kunci yang sama dengan Tanya AI).
use std::time::Duration;

use base64::Engine;
use serde_json::{json, Value};

use crate::net;

/// Model paling ringan didahulukan: cepat dan kuota gratisnya paling besar.
const MODELS: [&str; 3] = ["gemini-flash-lite-latest", "gemini-flash-latest", "gemini-2.5-flash"];

/// Suara mono 16 bit sebagai berkas WAV di memori.
pub fn wav_bytes(samples: &[f32], rate: u32) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(&wav_header(rate, data));
    for s in samples {
        out.extend_from_slice(&to_i16(*s).to_le_bytes());
    }
    out
}

pub fn to_i16(s: f32) -> i16 {
    (s.clamp(-1.0, 1.0) * 32767.0) as i16
}

pub fn wav_header(rate: u32, data_len: u32) -> [u8; 44] {
    let mut h = [0u8; 44];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36 + data_len).to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes()); // PCM
    h[22..24].copy_from_slice(&1u16.to_le_bytes()); // mono
    h[24..28].copy_from_slice(&rate.to_le_bytes());
    h[28..32].copy_from_slice(&(rate * 2).to_le_bytes());
    h[32..34].copy_from_slice(&2u16.to_le_bytes());
    h[34..36].copy_from_slice(&16u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_len.to_le_bytes());
    h
}

fn body(wav: &[u8], language: &str) -> Value {
    let hint = match language {
        "id" => " The speech is most likely in Indonesian.",
        "en" => " The speech is most likely in English.",
        _ => "",
    };
    let prompt = format!(
        "Transcribe the speech in this audio verbatim, in the language actually spoken.{hint} \
         Reply with the transcript only: no quotes, no timestamps, no comments. \
         If there is no intelligible speech, reply with exactly [diam]."
    );
    json!({
        "contents": [{
            "role": "user",
            "parts": [
                { "text": prompt },
                { "inline_data": { "mime_type": "audio/wav", "data": base64::engine::general_purpose::STANDARD.encode(wav) } }
            ]
        }],
        "generationConfig": { "temperature": 0 }
    })
}

/// Ambil teks dari jawaban Gemini. Kosong bila tidak ada ucapan.
fn reply_text(v: &Value) -> String {
    let text: String = v
        .pointer("/candidates/0/content/parts")
        .and_then(|p| p.as_array())
        .map(|parts| {
            parts
                .iter()
                .filter(|p| p.get("thought").and_then(|t| t.as_bool()) != Some(true))
                .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                .collect()
        })
        .unwrap_or_default();
    let text = text.trim().trim_matches('"').trim();
    if text.eq_ignore_ascii_case("[diam]") {
        String::new()
    } else {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

/// `samples` mono 16 kHz.
pub async fn transcribe(key: &str, samples: &[f32], language: &str) -> Result<String, String> {
    let request = body(&wav_bytes(samples, 16_000), language);
    let mut last = String::from("MODEL_NOT_FOUND");
    for model in MODELS {
        for attempt in 0..3 {
            match net::generate(key, model, &request).await {
                Ok(v) => return Ok(reply_text(&v)),
                Err(e) => last = e,
            }
            // Batas pemakaian gratis: tunggu sebentar lalu coba lagi.
            if last == "RATE_LIMIT" || last.starts_with("HTTP 5") {
                let wait = Duration::from_secs(4 << attempt);
                let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(wait)).await;
                continue;
            }
            break;
        }
        if last != "MODEL_NOT_FOUND" {
            break;
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kepala_wav_benar() {
        let w = wav_bytes(&[0.0, 1.0, -1.0], 16_000);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 6);
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()), 6);
        assert_eq!(i16::from_le_bytes(w[46..48].try_into().unwrap()), 32767);
    }

    #[test]
    fn jawaban_diam_menjadi_kosong() {
        let v = |t: &str| json!({ "candidates": [{ "content": { "parts": [{ "text": t }] } }] });
        assert_eq!(reply_text(&v("[diam]")), "");
        assert_eq!(reply_text(&v("\"Halo semua,\n apa kabar\"")), "Halo semua, apa kabar");
        assert_eq!(reply_text(&json!({})), "");
    }
}
