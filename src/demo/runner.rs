use super::report::{
    DemoStepRecord, pick_guaranteed_blunder, save_color_image, snapshot_record,
    write_evidence_report,
};
use super::stages::DemoStage;
use eframe::egui;
use sandrone_chess::audio::VoicePlayer;
use sandrone_chess::engine::{Difficulty, fallback::parse_uci_move};
use sandrone_chess::game::{EngineWorker, GameState, PlayMode, TurnPhase};
use sandrone_chess::ui::board::BoardUiState;
use shakmaty::Color;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Automated multi-round GUI walkthrough capturing screenshots and evidence JSON.
pub struct DemoRunner {
    out_dir: PathBuf,
    stage: DemoStage,
    settle_frames: u8,
    settle_since: Option<Instant>,
    waiting_screenshot: Option<String>,
    best_after_retry_uci: Option<String>,
    records: Vec<DemoStepRecord>,
    started_at: Instant,
}

impl DemoRunner {
    pub fn new(out_dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&out_dir);
        Self {
            out_dir,
            stage: DemoStage::WaitInitialRender,
            settle_frames: 0,
            settle_since: None,
            waiting_screenshot: None,
            best_after_retry_uci: None,
            records: Vec::new(),
            started_at: Instant::now(),
        }
    }

    fn settled(&mut self, ctx: &egui::Context, min_frames: u8) -> bool {
        self.settle_frames = self.settle_frames.saturating_add(1);
        let since = *self.settle_since.get_or_insert_with(Instant::now);
        ctx.request_repaint();
        self.settle_frames >= min_frames && since.elapsed() >= Duration::from_millis(320)
    }

    fn enter_stage(&mut self, next: DemoStage) {
        self.stage = next;
        self.settle_frames = 0;
        self.settle_since = None;
    }

    fn request_shot(&mut self, ctx: &egui::Context, filename: &str) {
        self.waiting_screenshot = Some(filename.to_owned());
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
    }

    pub fn tick(
        &mut self,
        ctx: &egui::Context,
        game: &mut GameState,
        worker: &EngineWorker,
        audio: &mut VoicePlayer,
        board_ui: &mut BoardUiState,
    ) {
        if self.started_at.elapsed() > Duration::from_secs(90) {
            write_evidence_report(&self.out_dir, game, &self.records);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if let Some(filename) = self.waiting_screenshot.clone() {
            let captured = ctx.input(|i| {
                i.events.iter().find_map(|ev| match ev {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(color_img) = captured {
                save_color_image(&self.out_dir.join(&filename), &color_img);
                self.records.push(snapshot_record(&filename, game));
                self.waiting_screenshot = None;
                self.stage = self.stage.next_after_capture();
            }
            return;
        }

        match self.stage {
            DemoStage::WaitInitialRender => {
                if !game.engine_name.contains("正在連線") && self.settled(ctx, 6) {
                    self.enter_stage(DemoStage::Capture01Start);
                } else {
                    ctx.request_repaint();
                }
            }
            DemoStage::Capture01Start => self.request_shot(ctx, "01_opening_start.png"),
            DemoStage::PlayE4 => {
                if let Some(mv) = parse_uci_move(&game.pos, "e2e4") {
                    let _ = game.submit_player_move(mv, worker);
                    self.enter_stage(DemoStage::WaitE4AndAi);
                }
            }
            DemoStage::WaitE4AndAi => {
                if matches!(game.phase, TurnPhase::PlayerTurn) && game.moves.len() >= 2 && self.settled(ctx, 4) {
                    self.enter_stage(DemoStage::Capture02Encouraged);
                }
            }
            DemoStage::Capture02Encouraged => self.request_shot(ctx, "02_encouraged_e4.png"),
            DemoStage::PlayGuaranteedBlunder => {
                if let Some(blunder_mv) = pick_guaranteed_blunder(&game.pos) {
                    let _ = game.submit_player_move(blunder_mv, worker);
                    self.enter_stage(DemoStage::WaitBlunderPaused);
                }
            }
            DemoStage::WaitBlunderPaused => {
                if let TurnPhase::AwaitingDiscouragedDecision(fb) = &game.phase {
                    self.best_after_retry_uci = fb.best_uci.clone();
                    if self.settled(ctx, 4) {
                        self.enter_stage(DemoStage::Capture03DiscouragedPaused);
                    }
                } else if matches!(game.phase, TurnPhase::PlayerTurn) {
                    self.stage = DemoStage::PlayGuaranteedBlunder;
                }
            }
            DemoStage::Capture03DiscouragedPaused => {
                self.request_shot(ctx, "03_discouraged_blunder_paused.png")
            }
            DemoStage::ClickRetryAndPlayBest => {
                board_ui.clear();
                game.retry_discouraged_move(audio);
                if let Some(best_uci) = self.best_after_retry_uci.clone()
                    && let Some(mv) = parse_uci_move(&game.pos, &best_uci)
                {
                    let _ = game.submit_player_move(mv, worker);
                    self.enter_stage(DemoStage::WaitRetryBestAndAi);
                }
            }
            DemoStage::WaitRetryBestAndAi => {
                if matches!(game.phase, TurnPhase::PlayerTurn) && game.moves.len() >= 4 && self.settled(ctx, 4) {
                    self.enter_stage(DemoStage::Capture04RetryEncouraged);
                }
            }
            DemoStage::Capture04RetryEncouraged => {
                self.request_shot(ctx, "04_retry_and_encouraged.png")
            }
            DemoStage::RequestHint => {
                game.request_hint(worker, audio);
                self.enter_stage(DemoStage::WaitHintReady);
            }
            DemoStage::WaitHintReady => {
                if game.active_hint.is_some() && self.settled(ctx, 4) {
                    self.enter_stage(DemoStage::Capture05Hint);
                }
            }
            DemoStage::Capture05Hint => self.request_shot(ctx, "05_hint_midgame.png"),
            DemoStage::SetupRound2MatePosition => {
                board_ui.clear();
                game.new_game(PlayMode::VsAi(Color::White), Difficulty::Casual, worker, audio);
                let _ = game.load_fen("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4", worker);
                self.enter_stage(DemoStage::PlayScholarsMate);
            }
            DemoStage::PlayScholarsMate => {
                if let Some(mv) = parse_uci_move(&game.pos, "h5f7") {
                    let _ = game.submit_player_move(mv, worker);
                    self.enter_stage(DemoStage::WaitMateAnalyzed);
                }
            }
            DemoStage::WaitMateAnalyzed => {
                if matches!(game.phase, TurnPhase::GameOver(_)) && self.settled(ctx, 4) {
                    self.enter_stage(DemoStage::Capture06Checkmate);
                }
            }
            DemoStage::Capture06Checkmate => self.request_shot(ctx, "06_checkmate_endgame.png"),
            DemoStage::Done => {
                write_evidence_report(&self.out_dir, game, &self.records);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}
