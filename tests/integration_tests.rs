use rodio::{Decoder, Source};
use sandrone_chess::audio::{SfxKind, VoicePlayer, embedded_mp3, synthesize_sfx};
use sandrone_chess::coach::{MoveTier, VerdictKind, analyze_player_move};
use sandrone_chess::engine::fallback::FallbackEngine;
use sandrone_chess::engine::uci::UciStockfishEngine;
use sandrone_chess::engine::{ChessEngine, Difficulty, Score, fallback::parse_uci_move, find_stockfish_binary};
use sandrone_chess::game::{
    EngineWorker, ExplainRequest, GameOutcome, GameState, PlayMode, TurnPhase, build_explain_prompt,
};
use sandrone_chess::persona::director::VoiceDirector;
use sandrone_chess::persona::sandrone::{ALL_VOICELINE_IDS, SandroneMood, line_text};
use shakmaty::{Chess, Color, EnPassantMode, Position, fen::Fen};
use std::io::Cursor;
use std::time::{Duration, Instant};

#[test]
fn stockfish_19_uci_handshake_and_mate_in_one() {
    let path = find_stockfish_binary().expect("Stockfish binary should be installed");
    let mut engine = UciStockfishEngine::spawn(&path).expect("Stockfish UCI handshake should succeed");
    assert!(
        engine.name().contains("Stockfish"),
        "Unexpected engine name: {}",
        engine.name()
    );

    let mate_fen = "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4";
    let eval = engine
        .evaluate_position(mate_fen, 10, 2)
        .expect("Stockfish evaluation should succeed");
    let best = eval.best_line().expect("Should have PV line");
    assert_eq!(best.pv.first().map(String::as_str), Some("h5f7"));
    assert_eq!(best.score, Score::Mate(1));

    let best_mv = engine
        .best_move(mate_fen, Difficulty::Casual)
        .expect("best_move should succeed");
    assert_eq!(best_mv.uci, "h5f7");
}

#[test]
fn fallback_engine_solves_mate_in_one() {
    let mut engine = FallbackEngine::new();
    let mate_fen = "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4";
    let eval = engine
        .evaluate_position(mate_fen, 2, 1)
        .expect("Fallback eval should succeed");
    let best = eval.best_line().expect("Fallback should return PV line");
    assert_eq!(best.pv.first().map(String::as_str), Some("h5f7"));
    assert!(matches!(best.score, Score::Mate(m) if m > 0));
}

#[test]
fn coach_encourages_e4_opening_and_castling() {
    let mut engine = sandrone_chess::engine::create_default_engine();

    let start_fen = Fen::from_position(Chess::default(), EnPassantMode::Legal).to_string();
    let fb_e4 = analyze_player_move(engine.as_mut(), &start_fen, "e2e4")
        .expect("Analyze 1.e4 should succeed");
    assert_eq!(fb_e4.verdict, VerdictKind::Encouraged);
    assert!(matches!(fb_e4.tier, MoveTier::Best | MoveTier::Good));
    assert_eq!(fb_e4.sandrone_mood, SandroneMood::Pleased);
    assert!(!fb_e4.reasons.is_empty());

    let castle_fen = "r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";
    let fb_castle = analyze_player_move(engine.as_mut(), castle_fen, "e1g1")
        .expect("Analyze O-O should succeed");
    assert_eq!(fb_castle.verdict, VerdictKind::Encouraged);
    assert_eq!(fb_castle.voiceline_id, "encouraged_castle");
    assert!(
        fb_castle.reasons.iter().any(|r| r.contains("易位") || r.contains("國王")),
        "Expected castling reason, got {:?}",
        fb_castle.reasons
    );
}

#[test]
fn coach_discourages_hanging_queen_missed_mate_and_fools_mate() {
    let mut engine = sandrone_chess::engine::create_default_engine();

    let hang_queen_fen = "r1bqkbnr/pppp1ppp/2n5/4p2Q/4P3/8/PPPP1PPP/RNB1KBNR w KQkq - 2 3";
    let fb_hang = analyze_player_move(engine.as_mut(), hang_queen_fen, "h5e5")
        .expect("Analyze Qxe5?? should succeed");
    assert_eq!(fb_hang.verdict, VerdictKind::Discouraged);
    assert_eq!(fb_hang.tier, MoveTier::Blunder);
    assert_eq!(fb_hang.sandrone_mood, SandroneMood::Annoyed);
    assert!(fb_hang.cp_loss > 400);
    assert!(
        fb_hang
            .reasons
            .iter()
            .any(|r| r.contains("皇后") || r.contains("白吃") || r.contains("虧損") || r.contains("交換")),
        "Expected hanging piece reason, got {:?}",
        fb_hang.reasons
    );

    let mate_fen = "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4";
    let fb_missed = analyze_player_move(engine.as_mut(), mate_fen, "a2a3")
        .expect("Analyze missed mate should succeed");
    assert_eq!(fb_missed.verdict, VerdictKind::Discouraged);
    assert_eq!(fb_missed.tier, MoveTier::Blunder);
    assert_eq!(fb_missed.voiceline_id, "discouraged_missed_mate");
    assert_eq!(fb_missed.best_uci.as_deref(), Some("h5f7"));

    let fools_fen = "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2";
    let fb_fools = analyze_player_move(engine.as_mut(), fools_fen, "g2g4")
        .expect("Analyze g4?? should succeed");
    assert_eq!(fb_fools.verdict, VerdictKind::Discouraged);
    assert_eq!(fb_fools.tier, MoveTier::Blunder);
    assert_eq!(fb_fools.voiceline_id, "discouraged_allowed_mate");
}

#[test]
fn sandrone_voicelines_and_mp3_assets_are_valid() {
    for id in ALL_VOICELINE_IDS {
        let text = line_text(id);
        assert!(!text.is_empty(), "Missing text for {id}");
        assert!(!text.contains("AI") && !text.contains("模型"), "Out-of-character text in {id}: {text}");

        let bytes = embedded_mp3(id).unwrap_or_else(|| panic!("Missing embedded mp3 for {id}"));
        assert!(bytes.len() > 2000, "MP3 {id} unexpectedly small: {}", bytes.len());
        let decoder = Decoder::new(Cursor::new(bytes))
            .unwrap_or_else(|e| panic!("MP3 {id} failed rodio decode: {e}"));
        assert!(decoder.sample_rate() > 0, "Invalid sample rate in {id}");
        assert!(decoder.channels() > 0, "Invalid channel count in {id}");
        let peak = decoder.take(24_000).map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 100, "Decoded MP3 {id} appears silent (peak={peak})");
    }
}

#[test]
fn sandrone_portrait_assets_are_valid_pngs() {
    let portraits: [(&str, &[u8]); 3] = [
        ("neutral", include_bytes!("../assets/portraits/sandrone_neutral.png")),
        ("pleased", include_bytes!("../assets/portraits/sandrone_pleased.png")),
        ("annoyed", include_bytes!("../assets/portraits/sandrone_annoyed.png")),
    ];
    let png_magic = b"\x89PNG\r\n\x1a\n";
    for (label, bytes) in portraits {
        assert!(bytes.starts_with(png_magic), "Portrait {label} is not a true PNG file");
        let img = image::load_from_memory(bytes)
            .unwrap_or_else(|e| panic!("Portrait {label} failed PNG decode: {e}"));
        assert!(
            img.width() >= 128 && img.height() >= 128,
            "Portrait {label} too small: {}x{}",
            img.width(),
            img.height()
        );
    }
    assert_ne!(portraits[0].1, portraits[1].1, "neutral and pleased portraits must differ");
    assert_ne!(portraits[1].1, portraits[2].1, "pleased and annoyed portraits must differ");
    assert_ne!(portraits[0].1, portraits[2].1, "neutral and annoyed portraits must differ");
}

#[test]
fn headless_multi_round_coach_and_retry_flow() {
    let worker = EngineWorker::new();
    let mut audio = VoicePlayer::new(true);
    let mut game = GameState::new(PlayMode::VsAi(Color::White), Difficulty::Casual);

    wait_until(&mut game, &worker, &mut audio, |g| !g.engine_name.contains("正在連線"));

    let mv_e4 = parse_uci_move(&game.pos, "e2e4").unwrap();
    game.submit_player_move(mv_e4, &worker).unwrap();
    wait_until(&mut game, &worker, &mut audio, |g| {
        matches!(g.phase, TurnPhase::PlayerTurn) && g.moves.len() == 2
    });
    assert_eq!(game.moves[0].verdict, Some(VerdictKind::Encouraged));

    let mv_blunder = parse_uci_move(&game.pos, "e1e2").unwrap();
    game.submit_player_move(mv_blunder, &worker).unwrap();
    wait_until(&mut game, &worker, &mut audio, |g| {
        matches!(g.phase, TurnPhase::AwaitingDiscouragedDecision(_))
    });

    let recommended_uci = match &game.phase {
        TurnPhase::AwaitingDiscouragedDecision(fb) => fb.best_uci.clone().unwrap(),
        _ => unreachable!(),
    };

    game.retry_discouraged_move(&mut audio);
    assert!(matches!(game.phase, TurnPhase::PlayerTurn));
    assert_eq!(game.moves.len(), 2);

    let mv_best = parse_uci_move(&game.pos, &recommended_uci).unwrap();
    game.submit_player_move(mv_best, &worker).unwrap();
    wait_until(&mut game, &worker, &mut audio, |g| {
        matches!(g.phase, TurnPhase::PlayerTurn) && g.moves.len() == 4
    });
    assert_eq!(game.moves[2].verdict, Some(VerdictKind::Encouraged));

    game.new_game(PlayMode::VsAi(Color::White), Difficulty::Casual, &worker, &mut audio);
    game.load_fen("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4", &worker)
        .unwrap();
    let mate_mv = parse_uci_move(&game.pos, "h5f7").unwrap();
    game.submit_player_move(mate_mv, &worker).unwrap();
    wait_until(&mut game, &worker, &mut audio, |g| {
        matches!(g.phase, TurnPhase::GameOver(GameOutcome::WhiteWins))
    });
}

#[test]
fn promotion_moves_are_analyzed_and_applied_cleanly() {
    let mut engine = sandrone_chess::engine::create_default_engine();
    let white_promo_fen = "4k3/P7/8/8/8/8/8/4K3 w - - 0 1";
    let fb_q = analyze_player_move(engine.as_mut(), white_promo_fen, "a7a8q")
        .expect("White promotion to Queen should analyze cleanly");
    assert_eq!(fb_q.verdict, VerdictKind::Encouraged);
    assert!(fb_q.played_san.contains("=Q"));

    let black_cap_promo_fen = "4k3/8/8/8/8/8/6p1/4K2R b - - 0 1";
    let fb_bn = analyze_player_move(engine.as_mut(), black_cap_promo_fen, "g2h1n")
        .expect("Black capture-promotion to Knight should analyze cleanly");
    assert!(fb_bn.played_san.contains("=N"));

    let worker = EngineWorker::new();
    let mut game = GameState::new(PlayMode::Sandbox, Difficulty::Casual);
    game.load_fen(white_promo_fen, &worker).unwrap();
    let promo_mv = parse_uci_move(&game.pos, "a7a8q").unwrap();
    game.submit_player_move(promo_mv, &worker).unwrap();
    assert_eq!(game.moves[0].uci, "a7a8q");
    assert!(game.pos.board().piece_at(shakmaty::Square::A8).is_some());
}

#[test]
fn voice_director_avoids_repetition_and_paces_routine_moves() {
    let mut dir = VoiceDirector::default();

    let (v1, speak1) = dir.decide_move_speech("encouraged_good", VerdictKind::Encouraged, false);
    let (v2, speak2) = dir.decide_move_speech("encouraged_good", VerdictKind::Encouraged, false);
    let (v3, speak3) = dir.decide_move_speech("encouraged_good", VerdictKind::Encouraged, false);
    let (v4, speak4) = dir.decide_move_speech("encouraged_good", VerdictKind::Encouraged, false);

    assert!(speak1);
    assert!(!speak2);
    assert!(!speak3);
    assert!(speak4);
    assert_ne!(v1, v2);
    assert_ne!(v2, v3);
    assert_ne!(v3, v4);

    let (d1, speak_d1) = dir.decide_move_speech("discouraged_blunder", VerdictKind::Discouraged, false);
    let (d2, speak_d2) = dir.decide_move_speech("discouraged_blunder", VerdictKind::Discouraged, false);
    assert!(speak_d1 && speak_d2);
    assert_ne!(d1, d2);

    let (_t, speak_tac) = dir.decide_move_speech("encouraged_check", VerdictKind::Encouraged, true);
    assert!(speak_tac);
}

#[test]
fn procedural_sfx_buffers_are_audible_and_finite() {
    let kinds = [
        SfxKind::Move,
        SfxKind::Capture,
        SfxKind::Castle,
        SfxKind::Check,
        SfxKind::Promote,
        SfxKind::GameStart,
        SfxKind::GameWin,
        SfxKind::GameLoss,
        SfxKind::GameDraw,
        SfxKind::Retry,
        SfxKind::Click,
    ];
    for kind in kinds {
        let buf = synthesize_sfx(kind);
        assert!(!buf.is_empty(), "SFX buffer empty for {kind:?}");
        assert!(buf.iter().all(|s| s.is_finite()), "Non-finite sample in {kind:?}");
        let peak = buf.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
        assert!(peak > 0.05, "SFX {kind:?} too quiet: peak={peak}");
    }
}

#[test]
fn explain_prompt_contains_full_chess_context() {
    let mut engine = sandrone_chess::engine::create_default_engine();
    let fen = "r1bqkbnr/pppp1ppp/2n5/4p2Q/4P3/8/PPPP1PPP/RNB1KBNR w KQkq - 2 3";
    let fb = analyze_player_move(engine.as_mut(), fen, "h5e5").unwrap();
    let prompt = build_explain_prompt(&ExplainRequest {
        req_id: 7,
        feedback: fb.clone(),
        history_san: vec!["e4".into(), "e5".into(), "Qh5".into(), "Nc6".into()],
        player_color: Color::White,
    });
    assert!(prompt.contains(&fb.before_fen));
    assert!(prompt.contains(&fb.played_san));
    assert!(prompt.contains(fb.best_san.as_deref().unwrap()));
    assert!(prompt.contains("桑多涅"));
    assert!(prompt.contains("旅行者"));
}

fn wait_until<F>(game: &mut GameState, worker: &EngineWorker, audio: &mut VoicePlayer, pred: F)
where
    F: Fn(&GameState) -> bool,
{
    let start = Instant::now();
    while !pred(game) {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "Timed out waiting for game state; current phase={:?}, err={:?}",
            game.phase,
            game.status_error
        );
        game.poll_engine(worker, audio);
        std::thread::sleep(Duration::from_millis(10));
    }
}
