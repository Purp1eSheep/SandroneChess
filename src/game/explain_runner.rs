use super::explain::{ExplainEvent, ExplainRequest};
use crate::coach::VerdictKind;
use crate::persona::sandrone::SandroneMood;
use serde::Deserialize;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;

#[derive(Deserialize)]
struct DaemonResp {
    ready: Option<bool>,
    ok: Option<bool>,
    error: Option<String>,
}

pub(super) struct F5Daemon {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl F5Daemon {
    pub(super) fn spawn() -> Result<Self, String> {
        let python = resolve_tts_python();
        let script = resolve_tts_script()?;
        let mut cmd = Command::new(&python);
        cmd.arg(&script)
            .args(["--daemon", "--threads", "8", "--nfe-step", "8"])
            .env("HF_HUB_OFFLINE", "1")
            .env("MPLCONFIGDIR", "/tmp/matplotlib")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("無法啟動語音合成引擎 ({python}): {e}"))?;
        let stdin = child.stdin.take().ok_or("語音引擎 stdin 不可用")?;
        let stdout_raw = child.stdout.take().ok_or("語音引擎 stdout 不可用")?;
        let mut stdout = BufReader::new(stdout_raw);

        let mut line = String::new();
        stdout
            .read_line(&mut line)
            .map_err(|e| format!("讀取語音引擎就緒狀態失敗: {e}"))?;
        let resp: DaemonResp = serde_json::from_str(line.trim())
            .map_err(|e| format!("語音引擎啟動輸出異常: {e} ({line})"))?;
        if resp.ready != Some(true) {
            return Err("語音引擎未能完成初始化".to_owned());
        }

        Ok(Self {
            child,
            stdin,
            stdout,
        })
    }

    pub(super) fn synthesize_wav(
        &mut self,
        text: &str,
        mood: SandroneMood,
        req_id: u64,
    ) -> Result<Arc<[u8]>, String> {
        let out_path = std::env::temp_dir().join(format!(
            "sandrone_explain_{}_{}.wav",
            std::process::id(),
            req_id
        ));
        let mood_str = match mood {
            SandroneMood::Neutral => "neutral",
            SandroneMood::Pleased => "pleased",
            SandroneMood::Annoyed => "annoyed",
        };
        let payload = serde_json::json!({
            "text": text,
            "mood": mood_str,
            "out": out_path.to_string_lossy(),
            "nfe_step": 8
        });
        writeln!(self.stdin, "{payload}").map_err(|e| format!("送出語音請求失敗: {e}"))?;
        self.stdin
            .flush()
            .map_err(|e| format!("刷新語音請求失敗: {e}"))?;

        let mut line = String::new();
        self.stdout
            .read_line(&mut line)
            .map_err(|e| format!("讀取語音合成結果失敗: {e}"))?;
        let resp: DaemonResp =
            serde_json::from_str(line.trim()).map_err(|e| format!("解析語音回應失敗: {e}"))?;
        if resp.ok != Some(true) {
            return Err(resp.error.unwrap_or_else(|| "語音合成失敗".to_owned()));
        }
        let bytes = std::fs::read(&out_path).map_err(|e| format!("讀取合成音檔失敗: {e}"))?;
        let _ = std::fs::remove_file(&out_path);
        Ok(Arc::from(bytes))
    }

    pub(super) fn shutdown(mut self) {
        let _ = writeln!(self.stdin, "{{\"quit\": true}}");
        let _ = self.stdin.flush();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(super) fn run_explain_job(
    req: &ExplainRequest,
    evt_tx: &Sender<ExplainEvent>,
    daemon_slot: &mut Option<F5Daemon>,
) {
    // Spawn F5-TTS warm daemon concurrently while `agy` runs so model load overlaps LLM inference.
    let spawn_handle = if daemon_slot.is_none() {
        Some(thread::spawn(F5Daemon::spawn))
    } else {
        None
    };

    let agy_res = invoke_agy_explain(req);

    if let Some(handle) = spawn_handle
        && let Ok(Ok(d)) = handle.join()
    {
        *daemon_slot = Some(d);
    }

    let text = match agy_res {
        Ok(t) => t,
        Err(err) => {
            let _ = evt_tx.send(ExplainEvent::Failed {
                req_id: req.req_id,
                error: err,
            });
            return;
        }
    };

    let _ = evt_tx.send(ExplainEvent::TextReady {
        req_id: req.req_id,
        text: text.clone(),
    });

    if daemon_slot.is_none() {
        match F5Daemon::spawn() {
            Ok(d) => *daemon_slot = Some(d),
            Err(err) => {
                let _ = evt_tx.send(ExplainEvent::Failed {
                    req_id: req.req_id,
                    error: err,
                });
                return;
            }
        }
    }

    let mood = match req.feedback.verdict {
        VerdictKind::Encouraged => SandroneMood::Pleased,
        VerdictKind::Discouraged => SandroneMood::Annoyed,
    };

    if let Some(daemon) = daemon_slot.as_mut() {
        match daemon.synthesize_wav(&text, mood, req.req_id) {
            Ok(audio_bytes) => {
                let _ = evt_tx.send(ExplainEvent::AudioReady {
                    req_id: req.req_id,
                    text,
                    audio_bytes,
                });
            }
            Err(err) => {
                *daemon_slot = None;
                let _ = evt_tx.send(ExplainEvent::Failed {
                    req_id: req.req_id,
                    error: err,
                });
            }
        }
    }
}

fn invoke_agy_explain(req: &ExplainRequest) -> Result<String, String> {
    let agy_bin = resolve_agy_binary();
    let prompt = super::explain::build_explain_prompt(req);
    let output = Command::new(&agy_bin)
        .current_dir(std::env::temp_dir())
        .args([
            "--print",
            &prompt,
            "--disable-slash-commands",
            "--output-format",
            "text",
            "--effort",
            "low",
            "--print-timeout",
            "60s",
            "--mode",
            "plan",
        ])
        .output()
        .map_err(|e| format!("無法執行 agy ({agy_bin}): {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet: String = stderr.lines().take(3).collect::<Vec<_>>().join(" ");
        return Err(format!("agy 回傳錯誤 ({}): {snippet}", output.status));
    }

    let cleaned = strip_ansi(&String::from_utf8_lossy(&output.stdout))
        .trim()
        .to_owned();
    if cleaned.is_empty() {
        return Err("agy 未回傳任何解釋內容".to_owned());
    }
    Ok(cleaned)
}

fn resolve_agy_binary() -> String {
    if let Ok(p) = std::env::var("SANDRONE_AGY_PATH")
        && !p.trim().is_empty()
    {
        return p;
    }
    if let Ok(home) = std::env::var("HOME") {
        let local = PathBuf::from(home).join(".local/bin/agy");
        if local.is_file() {
            return local.to_string_lossy().into_owned();
        }
    }
    "agy".to_owned()
}

fn resolve_tts_python() -> String {
    if let Ok(p) = std::env::var("SANDRONE_TTS_PYTHON")
        && !p.trim().is_empty()
    {
        return p;
    }
    let repo_venv = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".venv/bin/python");
    if repo_venv.is_file() {
        return repo_venv.to_string_lossy().into_owned();
    }
    let tmp_venv = PathBuf::from("/tmp/f5tts-venv/bin/python");
    if tmp_venv.is_file() {
        return tmp_venv.to_string_lossy().into_owned();
    }
    "python3".to_owned()
}

fn resolve_tts_script() -> Result<PathBuf, String> {
    let manifest_script =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/clone_sandrone_voicelines.py");
    if manifest_script.is_file() {
        return Ok(manifest_script);
    }
    let cwd_script = PathBuf::from("scripts/clone_sandrone_voicelines.py");
    if cwd_script.is_file() {
        return Ok(cwd_script);
    }
    Err("找不到 scripts/clone_sandrone_voicelines.py".to_owned())
}

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for ch in chars.by_ref() {
                if ch.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}
