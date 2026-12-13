use crate::coach::{CoachFeedback, analyze_player_move, pv_uci_to_san};
use crate::engine::{
    ChessEngine, Difficulty, EngineMove, Score, create_default_engine, fallback::parse_uci_move,
};
use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::{CastlingMode, Chess, Position};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

pub(super) enum EngineCommand {
    EvaluateMove {
        req_id: u64,
        before_fen: String,
        played_uci: String,
    },
    RequestAiMove {
        req_id: u64,
        fen: String,
        difficulty: Difficulty,
    },
    RequestHint {
        req_id: u64,
        fen: String,
    },
    Shutdown,
}

pub enum EngineEvent {
    Ready {
        engine_name: String,
    },
    MoveEvaluated {
        req_id: u64,
        feedback: Result<Box<CoachFeedback>, String>,
    },
    AiMoveReady {
        req_id: u64,
        result: Result<EngineMove, String>,
    },
    HintReady {
        req_id: u64,
        best_uci: Option<String>,
        best_san: Option<String>,
        pv_san: Vec<String>,
        score_white: Option<Score>,
    },
}

/// Dedicated background engine thread keeping Stockfish calls off the GUI thread.
pub struct EngineWorker {
    tx: Sender<EngineCommand>,
    rx: Receiver<EngineEvent>,
    join: Option<JoinHandle<()>>,
}

impl EngineWorker {
    pub fn new() -> Self {
        Self::with_factory(create_default_engine)
    }

    pub fn with_factory<F>(factory: F) -> Self
    where
        F: FnOnce() -> Box<dyn ChessEngine> + Send + 'static,
    {
        let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<EngineEvent>();

        let join = thread::spawn(move || {
            let mut engine = factory();
            let _ = evt_tx.send(EngineEvent::Ready {
                engine_name: engine.name().to_owned(),
            });

            while let Ok(cmd) = cmd_rx.recv() {
                match cmd {
                    EngineCommand::EvaluateMove {
                        req_id,
                        before_fen,
                        played_uci,
                    } => {
                        let feedback =
                            analyze_player_move(engine.as_mut(), &before_fen, &played_uci)
                                .map(Box::new);
                        let _ = evt_tx.send(EngineEvent::MoveEvaluated { req_id, feedback });
                    }
                    EngineCommand::RequestAiMove {
                        req_id,
                        fen,
                        difficulty,
                    } => {
                        let result = engine.best_move(&fen, difficulty);
                        let _ = evt_tx.send(EngineEvent::AiMoveReady { req_id, result });
                    }
                    EngineCommand::RequestHint { req_id, fen } => {
                        let event = compute_hint_event(engine.as_mut(), req_id, &fen);
                        let _ = evt_tx.send(event);
                    }
                    EngineCommand::Shutdown => break,
                }
            }
        });

        Self {
            tx: cmd_tx,
            rx: evt_rx,
            join: Some(join),
        }
    }

    pub(super) fn send(&self, cmd: EngineCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn try_recv(&self) -> Option<EngineEvent> {
        self.rx.try_recv().ok()
    }
}

impl Default for EngineWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for EngineWorker {
    fn drop(&mut self) {
        let _ = self.tx.send(EngineCommand::Shutdown);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

fn empty_hint(req_id: u64) -> EngineEvent {
    EngineEvent::HintReady {
        req_id,
        best_uci: None,
        best_san: None,
        pv_san: Vec::new(),
        score_white: None,
    }
}

fn compute_hint_event(engine: &mut dyn ChessEngine, req_id: u64, fen: &str) -> EngineEvent {
    let Ok(parsed) = fen.parse::<Fen>() else {
        return empty_hint(req_id);
    };
    let Ok(pos) = parsed.into_position::<Chess>(CastlingMode::Standard) else {
        return empty_hint(req_id);
    };
    let Ok(eval) = engine.evaluate_position(fen, 12, 1) else {
        return empty_hint(req_id);
    };
    let Some(line) = eval.best_line() else {
        return empty_hint(req_id);
    };

    let best_uci = line.pv.first().cloned();
    let best_san = best_uci
        .as_deref()
        .and_then(|u| parse_uci_move(&pos, u))
        .map(|m| SanPlus::from_move(pos.clone(), &m).to_string());
    let pv_san = pv_uci_to_san(&pos, &line.pv, 5);
    let score_white = Some(line.score.to_white_pov(pos.turn()));

    EngineEvent::HintReady {
        req_id,
        best_uci,
        best_san,
        pv_san,
        score_white,
    }
}
