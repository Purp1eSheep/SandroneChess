use super::explain_runner::{F5Daemon, run_explain_job};
use crate::coach::CoachFeedback;
use shakmaty::Color;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone)]
pub struct ExplainRequest {
    pub req_id: u64,
    pub feedback: CoachFeedback,
    pub history_san: Vec<String>,
    pub player_color: Color,
}

#[derive(Debug, Clone)]
pub enum ExplainEvent {
    TextReady {
        req_id: u64,
        text: String,
    },
    AudioReady {
        req_id: u64,
        text: String,
        audio_bytes: Arc<[u8]>,
    },
    Failed {
        req_id: u64,
        error: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ExplainState {
    #[default]
    Idle,
    ThinkingText {
        req_id: u64,
    },
    SynthesizingVoice {
        req_id: u64,
        text: String,
    },
    Ready {
        req_id: u64,
        text: String,
    },
    Error(String),
}

enum ExplainCommand {
    Explain(Box<ExplainRequest>),
    Shutdown,
}

/// Dedicated background worker calling `agy --print` + warm F5-TTS daemon without blocking Stockfish.
pub struct ExplainWorker {
    tx: Sender<ExplainCommand>,
    rx: Receiver<ExplainEvent>,
    join: Option<JoinHandle<()>>,
}

impl ExplainWorker {
    pub fn new() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<ExplainCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<ExplainEvent>();

        let join = thread::spawn(move || {
            let mut daemon: Option<F5Daemon> = None;
            while let Ok(cmd) = cmd_rx.recv() {
                match cmd {
                    ExplainCommand::Shutdown => break,
                    ExplainCommand::Explain(req) => run_explain_job(&req, &evt_tx, &mut daemon),
                }
            }
            if let Some(d) = daemon.take() {
                d.shutdown();
            }
        });

        Self {
            tx: cmd_tx,
            rx: evt_rx,
            join: Some(join),
        }
    }

    pub fn request(&self, req: ExplainRequest) {
        let _ = self.tx.send(ExplainCommand::Explain(Box::new(req)));
    }

    pub fn try_recv(&self) -> Option<ExplainEvent> {
        self.rx.try_recv().ok()
    }
}

impl Default for ExplainWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ExplainWorker {
    fn drop(&mut self) {
        let _ = self.tx.send(ExplainCommand::Shutdown);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

/// Build the Traditional Chinese Sandrone coaching prompt with full engine & board context.
pub fn build_explain_prompt(req: &ExplainRequest) -> String {
    let fb = &req.feedback;
    let side = match req.player_color {
        Color::White => "白方",
        Color::Black => "黑方",
    };
    let history = if req.history_san.is_empty() {
        "（開局第一步）".to_owned()
    } else {
        req.history_san.join(" ")
    };
    let best = fb.best_san.as_deref().unwrap_or("無");
    let best_pv = if fb.best_pv_san.is_empty() {
        "無".to_owned()
    } else {
        fb.best_pv_san.join(" ")
    };
    let refutation = if fb.refutation_pv_san.is_empty() {
        "無".to_owned()
    } else {
        fb.refutation_pv_san.join(" ")
    };
    let reasons = if fb.reasons.is_empty() {
        "無".to_owned()
    } else {
        fb.reasons.join("；")
    };

    format!(
        "你現在扮演《原神》愚人眾執行官第七席「桑多涅（木偶）」，正在指導「旅行者」下西洋棋（偶爾可提起法潔歐）。\n\
        請根據以下完整的盤面與 Stockfish 引擎分析，用毒舌但專業、傲嬌又真正切中要害的口吻，向旅行者口語解釋為什麼這步棋不好（或為什麼推薦這樣走）以及更佳走法的意義。\n\n\
        【對局上下文】\n\
        - 玩家執子：{side}\n\
        - 近期著法：{history}\n\
        - 走子前 FEN：{}\n\
        - 走子後 FEN：{}\n\
        - 玩家走法：{} ({})\n\
        - 判定等級：{} · {}\n\
        - 盤面評估變化：{} → {}（損失 {:.2} 兵）\n\
        - 引擎最佳走法：{best}（參考主變：{best_pv}）\n\
        - 對手反擊路線：{refutation}\n\
        - 引擎戰術摘要：{reasons}\n\n\
        【嚴格輸出要求】\n\
        1. 不要呼叫任何工具或檔案。\n\
        2. 只輸出 2 到 4 句繁體中文口語台詞（約 60 到 110 個中文字），適合直接讓語音合成朗讀。\n\
        3. 純文字輸出：不要 Markdown、不要條列符號、不要引號、不要括號備註、不要表情符號；棋步請寫得自然好唸（例如「走到 d4」或「用皇后吃掉」）。",
        fb.before_fen,
        fb.after_fen,
        fb.played_san,
        fb.played_uci,
        fb.verdict.label_zh(),
        fb.tier.label_zh(),
        fb.eval_before_white.format_white_pov(),
        fb.eval_after_white.format_white_pov(),
        fb.cp_loss as f32 / 100.0,
    )
}
