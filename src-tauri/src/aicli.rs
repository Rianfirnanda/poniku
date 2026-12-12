//! Menjawab pertanyaan lewat langganan AI yang sudah terpasang di laptop:
//! Claude Code (`claude`) atau Codex (`codex`). Pertanyaan dikirim lewat stdin,
//! tanpa alat apa pun, di folder kerja kosong milik Cilukba.
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
const TIMEOUT: Duration = Duration::from_secs(240);

#[derive(Default)]
pub struct AiCliState {
    child: Mutex<Option<u32>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliInfo {
    provider: String,
    path: Option<String>,
    version: Option<String>,
    /// Akun yang sedang masuk, misalnya "nama@contoh.com · pro" (hanya Claude Code).
    account: Option<String>,
}

fn exe_name(provider: &str) -> Option<&'static str> {
    match provider {
        "claude" => Some("claude"),
        "codex" => Some("codex"),
        _ => None,
    }
}

/// Urutkan nama folder versi seperti "2.1.337" secara angka, terbaru di depan.
fn newest_version_dir(root: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(root) else { return vec![] };
    let mut dirs: Vec<(Vec<u64>, PathBuf)> = rd
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let key = name.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect();
            (key, e.path())
        })
        .collect();
    dirs.sort_by(|a, b| b.0.cmp(&a.0));
    dirs.into_iter().map(|d| d.1).collect()
}

/// Cari program di PATH, lalu di tempat pemasangan yang umum.
pub fn find(provider: &str) -> Option<PathBuf> {
    let name = exe_name(provider)?;
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for ext in ["exe", "cmd"] {
                let p = dir.join(format!("{name}.{ext}"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let mut cands: Vec<PathBuf> = vec![];
    if let Some(h) = &home {
        cands.push(h.join(".local").join("bin").join(format!("{name}.exe")));
    }
    if let Some(a) = &appdata {
        cands.push(a.join("npm").join(format!("{name}.cmd")));
        let (root, sub) = if name == "claude" {
            (a.join("CindyGlobal").join("claude-code"), PathBuf::from("claude.exe"))
        } else {
            (a.join("CindyGlobal").join("codex-package"), PathBuf::from("bin").join("codex.exe"))
        };
        for d in newest_version_dir(&root) {
            cands.push(d.join(&sub));
        }
    }
    if let Some(l) = &local {
        cands.push(l.join("Programs").join(name).join(format!("{name}.exe")));
    }
    cands.into_iter().find(|p| p.is_file())
}

fn command_for(path: &Path) -> Command {
    let is_cmd = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"));
    let mut c = if is_cmd {
        let mut c = Command::new("cmd");
        c.arg("/D").arg("/C").arg(path);
        c
    } else {
        Command::new(path)
    };
    c.creation_flags(CREATE_NO_WINDOW);
    // Jangan bawa penanda sesi Claude Code dari proses induk, bila ada.
    for (k, _) in std::env::vars_os() {
        let k = k.to_string_lossy().to_string();
        if k == "CLAUDECODE" || k.starts_with("CLAUDE_CODE_") {
            c.env_remove(&k);
        }
    }
    c
}

fn version(path: &Path) -> Option<String> {
    let mut c = command_for(path);
    c.arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = c.spawn().ok()?;
    let out = wait(&mut child, Duration::from_secs(15)).ok()?;
    let line = out.0.lines().next()?.trim().to_string();
    (!line.is_empty()).then_some(line)
}

/// Tunggu proses selesai dengan batas waktu; kembalikan (stdout, stderr, kode keluar).
fn wait(child: &mut Child, limit: Duration) -> Result<(String, String, i32), String> {
    let mut so = child.stdout.take();
    let mut se = child.stderr.take();
    let t1 = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(o) = so.as_mut() {
            let _ = o.read_to_string(&mut s);
        }
        s
    });
    let t2 = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(o) = se.as_mut() {
            let _ = o.read_to_string(&mut s);
        }
        s
    });
    let start = Instant::now();
    let code = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st.code().unwrap_or(-1),
            Ok(None) if start.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("TIMEOUT".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(60)),
            Err(e) => return Err(e.to_string()),
        }
    };
    Ok((t1.join().unwrap_or_default(), t2.join().unwrap_or_default(), code))
}

/// Akun Claude Code yang dipakai Cilukba, dari `claude auth status`.
fn claude_account(path: &Path) -> Option<String> {
    let mut c = command_for(path);
    c.args(["auth", "status", "--json"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = c.spawn().ok()?;
    let out = wait(&mut child, Duration::from_secs(15)).ok()?;
    account_label(&out.0)
}

fn account_label(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json.trim()).ok()?;
    if v.get("loggedIn").and_then(|b| b.as_bool()) != Some(true) {
        return Some("belum masuk".into());
    }
    let who = v.get("email").and_then(|e| e.as_str()).unwrap_or("").to_string();
    let plan = v.get("subscriptionType").and_then(|e| e.as_str()).unwrap_or("").to_string();
    let label = [who, plan].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
    (!label.is_empty()).then_some(label)
}

#[tauri::command]
pub async fn ai_cli_status() -> Vec<CliInfo> {
    tauri::async_runtime::spawn_blocking(|| {
        ["claude", "codex"]
            .iter()
            .map(|p| {
                let path = find(p);
                let version = path.as_deref().and_then(version);
                let account = if *p == "claude" { path.as_deref().and_then(claude_account) } else { None };
                CliInfo { provider: p.to_string(), path: path.map(|x| x.to_string_lossy().to_string()), version, account }
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

/// Nama model hanya boleh berisi huruf, angka, dan tanda baca sederhana.
fn clean_model(m: &str) -> Option<String> {
    let m = m.trim();
    (!m.is_empty() && m.len() <= 64 && m.chars().all(|c| c.is_ascii_alphanumeric() || "._:-[]".contains(c))).then(|| m.to_string())
}

/// Ambil pesan galat yang berguna dari keluaran program.
fn error_text(stdout: &str, stderr: &str) -> String {
    let pick = |s: &str| {
        let lines: Vec<&str> = s
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.contains("codex_mcp") && !l.starts_with("WARNING") && !l.starts_with("- "))
            .collect();
        let err: Vec<&str> = lines.iter().copied().filter(|l| l.to_lowercase().contains("error")).collect();
        let chosen = if err.is_empty() { lines } else { err };
        // Codex kadang mencetak galat yang sama dua kali; buang awalan "ERROR:" dan baris kembar.
        let mut seen: Vec<String> = Vec::new();
        for l in chosen.iter().rev() {
            let clean = l.trim_start_matches("ERROR:").trim_start_matches("Error:").trim().to_string();
            if !clean.is_empty() && !seen.contains(&clean) {
                seen.push(clean);
            }
            if seen.len() == 3 {
                break;
            }
        }
        seen.reverse();
        seen.join("\n")
    };
    let a = pick(stdout);
    let msg = if a.is_empty() { pick(stderr) } else { a };
    let msg: String = msg.chars().take(500).collect();
    if msg.is_empty() { "Program AI berhenti tanpa pesan.".into() } else { msg }
}

#[tauri::command]
pub async fn ai_cli_ask(
    app: AppHandle,
    state: State<'_, AiCliState>,
    provider: String,
    model: String,
    system: String,
    prompt: String,
) -> Result<String, String> {
    let path = find(&provider).ok_or_else(|| format!("CLI_MISSING:{provider}"))?;
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("ai-workspace");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let is_exe = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));

    let mut c = command_for(&path);
    let mut input = prompt;
    if provider == "claude" {
        c.args(["-p", "--tools", "", "--strict-mcp-config", "--no-session-persistence", "--output-format", "text"]);
        if let Some(m) = clean_model(&model) {
            c.args(["--model", &m]);
        }
        // Lewat cmd.exe, teks bebas tidak aman sebagai argumen; masukkan ke stdin saja.
        if is_exe {
            c.args(["--system-prompt", &system]);
        } else {
            input = format!("{system}\n\n{input}");
        }
    } else {
        c.args([
            "exec",
            "--skip-git-repo-check",
            "--ephemeral",
            "--ignore-user-config",
            "--ignore-rules",
            "-s",
            "read-only",
            "--color",
            "never",
            "-c",
            "approval_policy=\"never\"",
            "-c",
            "model_reasoning_effort=\"low\"",
        ]);
        if let Some(m) = clean_model(&model) {
            c.args(["-m", &m]);
        }
        c.arg("-");
        input = format!("{system}\n\n{input}");
    }
    c.current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = c.spawn().map_err(|e| format!("Gagal menjalankan {}: {e}", path.display()))?;
    if let Ok(mut g) = state.child.lock() {
        *g = Some(child.id());
    }
    // Tulis pertanyaan di utas terpisah supaya tidak macet bila program lebih dulu menulis keluaran.
    if let Some(mut si) = child.stdin.take() {
        std::thread::spawn(move || {
            let _ = si.write_all(input.as_bytes());
        });
    }
    let res = tauri::async_runtime::spawn_blocking(move || wait(&mut child, TIMEOUT))
        .await
        .map_err(|e| e.to_string())?;
    if let Ok(mut g) = state.child.lock() {
        *g = None;
    }
    let (out, err, code) = res?;
    let text = out.trim().to_string();
    if code == 0 && !text.is_empty() {
        Ok(text)
    } else if code == 0 {
        Err("EMPTY".into())
    } else if is_auth_error(&format!("{out}\n{err}")) {
        Err(format!("CLI_AUTH:{}", error_text(&out, &err)))
    } else {
        Err(error_text(&out, &err))
    }
}

/// Program terpasang, tapi akunnya tidak bisa dipakai: sesi habis, belum masuk,
/// atau langganan akun yang masuk sedang bermasalah (misalnya pembayaran tertunggak).
fn is_auth_error(text: &str) -> bool {
    let t = text.to_lowercase();
    [
        "failed to authenticate",
        "oauth",
        "not logged in",
        "/login",
        "log in again",
        "please login",
        "unauthorized",
        "authentication_error",
        "invalid api key",
        "token expired",
        "refresh token",
        "payment is past due",
        "can't use your claude subscription",
        "renew at",
    ]
    .iter()
    .any(|k| t.contains(k))
}

/// Buka jendela Terminal untuk masuk ulang ke Claude Code atau Codex. Login dilakukan oleh
/// programnya sendiri (biasanya lewat browser); Cilukba tidak pernah melihat kata sandi atau token.
#[tauri::command]
pub fn ai_cli_login(provider: String) -> Result<(), String> {
    let path = find(&provider).ok_or_else(|| format!("CLI_MISSING:{provider}"))?;
    let sub = if provider == "claude" { "auth login --claudeai" } else { "login" };
    let mut c = Command::new("cmd");
    // cmd /K ""program" auth login": kutip terluar dibuang cmd, kutip di sekitar program tetap.
    c.raw_arg(format!("/D /K \"title Masuk {provider} & \"{}\" {sub}\"", path.display()));
    c.creation_flags(CREATE_NEW_CONSOLE);
    for (k, _) in std::env::vars_os() {
        let k = k.to_string_lossy().to_string();
        if k == "CLAUDECODE" || k.starts_with("CLAUDE_CODE_") || k == "CLAUDE_CONFIG_DIR" {
            c.env_remove(&k);
        }
    }
    c.spawn().map(|_| ()).map_err(|e| format!("Gagal membuka jendela masuk: {e}"))
}

/// Hentikan jawaban yang sedang berjalan.
#[tauri::command]
pub fn ai_cli_cancel(state: State<AiCliState>) {
    let pid = state.child.lock().ok().and_then(|mut g| g.take());
    if let Some(pid) = pid {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn galat_masuk_dikenali() {
        assert!(is_auth_error("Failed to authenticate: OAuth session expired and could not be refreshed"));
        assert!(is_auth_error("Invalid API key · Please run /login"));
        assert!(is_auth_error("ERROR: Not logged in. Run codex login"));
        assert!(is_auth_error("unexpected status 401 Unauthorized"));
        assert!(!is_auth_error("Batas pemakaian habis, coba lagi nanti"));
        assert!(!is_auth_error("model not found"));
        assert!(is_auth_error("Claude Code can't use your Claude subscription, usually because a payment is past due"));
    }

    #[test]
    fn label_akun() {
        let j = r#"{"loggedIn":true,"email":"a@b.c","subscriptionType":"pro"}"#;
        assert_eq!(account_label(j), Some("a@b.c · pro".into()));
        assert_eq!(account_label(r#"{"loggedIn":false}"#), Some("belum masuk".into()));
        assert_eq!(account_label("bukan json"), None);
    }

    #[test]
    fn model_dibersihkan() {
        assert_eq!(clean_model(" sonnet "), Some("sonnet".into()));
        assert_eq!(clean_model("gpt-5.1-codex"), Some("gpt-5.1-codex".into()));
        assert_eq!(clean_model("a b"), None);
        assert_eq!(clean_model("x&del"), None);
        assert_eq!(clean_model(""), None);
    }

    #[test]
    fn pesan_galat_kembar_dibuang() {
        let out = "ERROR: Batas habis.\nERROR: Batas habis.";
        assert_eq!(error_text(out, ""), "Batas habis.");
    }

    #[test]
    fn pesan_galat_dipilih() {
        let e = error_text("", "WARNING: x\n- y\n2026 ERROR codex_mcp::a: z\nERROR: not logged in\n");
        assert_eq!(e, "not logged in");
        assert_eq!(error_text("Akun bermasalah", ""), "Akun bermasalah");
    }
}
