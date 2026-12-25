# Sandrone Chess Coach — Agent Guide

Native Rust desktop chess application (`eframe`/`egui` + `shakmaty` + Stockfish 19 UCI) where Genshin Impact's **Sandrone (桑多涅 · 木偶)** coaches each move in Traditional Chinese as **Encouraged (`推薦走法`)** or **Discouraged (`不建議`)**, with Chess.com dark-charcoal/Tournament-Green UI, official Genshin Wiki portraits, and F5-TTS voice-cloned Mandarin audio.

> **Read this file first.** Every module boundary, invariant, and task entry point is indexed below so new sessions can jump straight to the target file without scanning the entire repository.

## Project Rules (Mandatory)
1. **No Self-Generated Portraits**: Never procedurally generate or AI-draw character art. Always source official Sandrone images online (`assets/portraits/sandrone_{neutral,pleased,annoyed}.png`) and record URLs + SHA-256 hashes in [`assets/SOURCES.md`](assets/SOURCES.md).
2. **No Generic TTS**: Never call generic/robotic speech synthesizers (`edge-tts`, `espeak`, `pyttsx3`, etc.). All voicelines (`assets/audio/*.mp3`) must be generated via [`scripts/clone_sandrone_voicelines.py`](scripts/clone_sandrone_voicelines.py) using `F5TTS_v1_Base` cloned from Sandrone's official Chinese VA (洪海天).
3. **Atomic Module Design**: Keep each Rust source file single-purpose and concise (target `<200` lines; split widgets/handlers into sibling modules rather than growing monoliths).
4. **Zero-Warning Policy**: All builds and tests must pass with `RUSTFLAGS="-D warnings"`.

## Quick Task Lookup ("Where to Edit")

| Task | Target File(s) & Key Symbols |
| :--- | :--- |
| Edit Sandrone's dialogue lines or add a voiceline ID | `src/persona/sandrone.rs` (`ALL_VOICELINE_IDS`, `line_text`), `src/persona/director.rs` (`VoiceDirector`), `src/audio/catalog.rs` (`embedded_mp3`), `scripts/clone_sandrone_voicelines.py` (`LINE_MOOD_MAP`) |
| Adjust voice playback, mute, volume, or board SFX | `src/audio/player.rs` (`VoicePlayer`), `src/audio/sfx.rs` (`SfxKind`, `synthesize_sfx`) |
| Swap character portraits or piece SVGs | `assets/portraits/*.png`, `assets/pieces/*.svg`, `src/ui/assets.rs` (`UiAssets::load`), `assets/SOURCES.md` |
| Change Encouraged/Discouraged `cp_loss` thresholds | `src/coach/verdict.rs` (`classify_move`, `select_voiceline_id`) |
| Edit Traditional Chinese coaching explanations | `src/coach/reasons.rs` (`build_reasons`), `src/coach/tactics.rs` (tactical detectors) |
| Change Stockfish analysis depth or difficulty strength | `src/coach/analyzer.rs` (`ANALYSIS_DEPTH`), `src/engine/uci.rs` (`best_move`) |
| Modify Stockfish path discovery or fallback search | `src/engine/discovery.rs` (`find_stockfish_binary`), `src/engine/fallback/` |
| Edit turn lifecycle, retry/play-anyway, explain, or undo | `src/game/actions.rs`, `src/game/events.rs`, `src/game/explain.rs`, `src/game/undo.rs`, `src/game/worker.rs` |
| Customize board rendering, animations, arrows, or promotion UI | `src/ui/board/{animation,render,overlays,input,promotion,geometry}.rs`, `src/ui/theme.rs` |
| Edit right-hand panel (top bar, coach card, verdict view, history) | `src/ui/coach_panel/{top_bar,coach_card,verdict_view,history}.rs` |
| Modify automated screenshot demo walkthrough | `src/demo/{stages,runner,report}.rs` |

## Architecture & Turn Lifecycle

```text
User / DemoRunner ─► GameState::submit_player_move (src/game/actions.rs)
                         │  phase = AnalyzingPlayerMove
                         ▼
                   EngineWorker thread (src/game/worker.rs)
                         │  analyze_player_move (src/coach/analyzer.rs)
                         ▼
                   GameState::poll_engine (src/game/events.rs)
                     ├─ Encouraged / Checkmate ─► Play AI move (or GameOver)
                     └─ Discouraged (cp_loss > 65 / blunder / allowed or missed mate)
                           │  phase = AwaitingDiscouragedDecision
                           ├─ retry_discouraged_move ─► revert + green best-move arrow
                           └─ play_anyway            ─► accept move & dispatch AI
```

## Core Data Contracts & Invariants
- **History Alignment**: `GameState.snapshots.len() == GameState.moves.len() + 1` at all times (`snapshots[0]` is the starting/loaded position).
- **Stale Async Event Guard**: Every async request bumps `GameState.active_req_id` (`bump_req_id()`). `poll_engine` (`handle_move_evaluated`, `handle_ai_move_ready`, `handle_hint_ready`) drops any `EngineEvent` whose `req_id != active_req_id` or whose `TurnPhase` no longer matches (safe against rapid Undo / New Game / Load FEN).
- **Score Perspective**: `Score` inside `PvLine` / `EngineMove` is side-to-move POV; `GameState.eval_white` and `CoachFeedback.eval_{before,after}_white` are always White POV via `Score::to_white_pov`.
- **Compile-Time Assets**: `src/audio/catalog.rs` and `src/ui/assets.rs` embed all 25 `.mp3`s, 12 piece `.svg`s, and 3 portrait `.png`s via `include_bytes!`; all asset files must exist before `cargo` compiles.

## Module & File Index

### Crate Root & Binary
- `src/lib.rs`: Exposes `audio`, `coach`, `engine`, `game`, `persona`, `ui`.
- `src/main.rs`: CLI `--demo-dir <path>` parser and `eframe::run_native` entrypoint.
- `src/app.rs`: `SandroneChessApp` top-level `eframe::App` layout (`eval_bar` + `board` + `coach_panel`) and engine/demo polling.

### Engine Layer (`src/engine/`)
- `src/engine/mod.rs`: `ChessEngine` trait + public re-exports.
- `src/engine/types.rs`: `Difficulty`, `Score` (Centipawn/Mate, POV helpers, eval bar fraction), `PvLine`, `PositionEval`, `EngineMove`.
- `src/engine/discovery.rs`: `find_stockfish_binary` (`SANDRONE_STOCKFISH_PATH`, `/usr/sbin/stockfish`, `/usr/bin/stockfish`, `PATH`) and `create_default_engine`.
- `src/engine/uci.rs`: `UciStockfishEngine` process driver (`Threads 1`, `Hash 16`, difficulty scaling, clean `quit`/kill `Drop`).
- `src/engine/uci_parser.rs`: `parse_uci_min` and `parse_info_line` for Stockfish `info` + `multipv` lines.
- `src/engine/fallback/mod.rs`: `FallbackEngine` (`ChessEngine` impl), `parse_fen`, `raw_to_score`, `parse_uci_move`.
- `src/engine/fallback/search.rs`: Alpha-beta + quiescence search (`search_root`, `order_moves`).
- `src/engine/fallback/eval.rs`: Material values (`piece_value`), piece-square tables, `evaluate_static`.

### Coach Analysis (`src/coach/`)
- `src/coach/mod.rs`: Public re-exports (`CoachFeedback`, `MoveTier`, `VerdictKind`, `analyze_player_move`, `pv_uci_to_san`).
- `src/coach/types.rs`: `VerdictKind`, `MoveTier`, `CoachFeedback`.
- `src/coach/analyzer.rs`: `analyze_player_move` (pre/post Stockfish depth-12 evals, cp-loss & mate checks).
- `src/coach/verdict.rs`: `classify_move` (Encouraged vs Discouraged thresholds) and `select_voiceline_id`.
- `src/coach/reasons.rs`: `ReasonInput`, `build_reasons` generating up to 3 Traditional Chinese tactical/positional reasons.
- `src/coach/tactics.rs`: `pv_uci_to_san`, `role_zh`, center/development/king-safety detectors, fork & material-PV simulation.

### Game State & Worker (`src/game/`)
- `src/game/mod.rs`: Public re-exports (`GameState`, `EngineWorker`, `PlayMode`, `TurnPhase`, `GameOutcome`, etc.).
- `src/game/types.rs`: `PlayMode`, `GameOutcome`, `TurnPhase`, `MoveHistoryItem`, `convert_outcome`, `parse_uci_squares`.
- `src/game/worker.rs`: `EngineWorker` background thread + `EngineCommand` / `EngineEvent` + `compute_hint_event`.
- `src/game/state.rs`: `GameState` fields, `new`, `current_fen`, `new_game`, `load_fen`.
- `src/game/explain.rs`, `src/game/explain_runner.rs`: `ExplainWorker` running `agy --print` + persistent `F5TTS_v1_Base` `--daemon` synthesis for on-demand coaching explanations.
- `src/game/actions.rs`: `submit_player_move`, `submit_player_move_with_drag`, `retry_discouraged_move`, `play_anyway`, `request_hint`, `request_explain`.
- `src/game/undo.rs`: `GameState::undo_last_turn`.
- `src/game/events.rs`: `poll_engine`, `poll_explain`, `handle_move_evaluated`, `handle_ai_move_ready`, `handle_hint_ready`, `advance_after_accepted_player_move`, `dispatch_ai_move`, `finish_game`.

### Persona, Audio, UI & Demo (`src/persona/`, `src/audio/`, `src/ui/`, `src/demo/`)
- `src/persona/mod.rs`, `src/persona/sandrone.rs`, `src/persona/director.rs`: `SandroneMood`, `ALL_VOICELINE_IDS` (25 IDs), `line_text(id)`, and `VoiceDirector` anti-repetition / speech-pacing director.
- `src/audio/mod.rs`, `src/audio/catalog.rs`, `src/audio/player.rs`, `src/audio/sfx.rs`: `embedded_mp3`, pure-Rust WAV + MP3 `VoicePlayer`, and `synthesize_sfx` tactile board SFX.
- `src/ui/theme.rs`: Chess.com dark-charcoal/green palette constants (`apply_chesscom_visuals`).
- `src/ui/fonts.rs`: `install_cjk_fonts` (loads `NotoSansCJK-Regular.ttc` index 3 for Traditional Chinese).
- `src/ui/assets.rs`: `UiAssets` rasterizing 12 bundled piece SVGs (`resvg`) and decoding 3 official Sandrone PNG portraits.
- `src/ui/eval_bar.rs`: Vertical animated evaluation bar (`draw_eval_bar`).
- `src/ui/board/mod.rs`, `animation.rs`, `geometry.rs`, `render.rs`, `overlays.rs`, `input.rs`, `promotion.rs`: 8x8 board, piece/castling/capture/arrow animations, check glow, legal dots/rings, red/green arrows, click/drag move resolution, board-anchored promotion picker.
- `src/ui/coach_panel/mod.rs`, `top_bar.rs`, `coach_card.rs`, `verdict_view.rs`, `history.rs`: Streamlined 3-zone right-hand coaching panel.
- `src/demo/mod.rs`, `stages.rs`, `runner.rs`, `report.rs`: Automated GUI walkthrough (`--demo-dir`) writing `01..06_*.png` and `evidence_report.json`.

### Tests, Scripts, Assets & Reports
- `tests/integration_tests.rs`: 7 integration tests (Stockfish 19 UCI, fallback mate-in-1, Encouraged/Discouraged verdicts, MP3 decode + sample peak check, PNG portrait validation, multi-round retry + checkmate flow).
- `scripts/clone_sandrone_voicelines.py`: F5-TTS voice-cloning generator reading `src/persona/sandrone.rs` and synthesizing `assets/audio/*.mp3` from official `.wav` refs (supports offline cached HuggingFace weights + `soundfile` loader).
- `assets/pieces/*.svg`: 12 Chess.com-style bold-outlined chess piece vectors.
- `assets/portraits/sandrone_{neutral,pleased,annoyed}.png`: Official Genshin Impact Wiki Sandrone PNG portraits (`256x256`).
- `assets/audio/*.mp3`: 17 F5-TTS voice-cloned Mandarin MP3 clips.
- `assets/SOURCES.md`: Provenance URLs, SHA-256 checksums, and synthesis specs for portraits and audio.
- `VERIFICATION_REPORT.md`: Evidence-backed build, test, asset, and `--demo-dir` verification summary.

## Commands & Environment Notes
- **Build & Test (zero warnings enforced)**:
  - `RUSTFLAGS="-D warnings" cargo clippy --all-targets -- -D warnings`
  - `RUSTFLAGS="-D warnings" cargo test --all-targets`
  - `RUSTFLAGS="-D warnings" cargo build --release`
- **Interactive Run**: `cargo run --release` (defaults to Stockfish 19 at `/usr/sbin/stockfish`; override via `SANDRONE_STOCKFISH_PATH`).
- **Live GUI Verification Run**: `./target/release/sandrone-chess --demo-dir ./verification_artifacts` (requires a live Wayland/X11 display compositor—do NOT run the GUI binary in a headless terminal or it will fail immediately with `WinitEvent`; `DemoRunner` waits `>= 320ms` per stage so `eval_bar` animations settle before screenshot capture).
- **Offline Voice Regeneration**:
  - `MPLCONFIGDIR=/tmp/matplotlib HF_HUB_OFFLINE=1 /tmp/f5tts-venv/bin/python scripts/clone_sandrone_voicelines.py` (with official `.wav` refs in `/tmp/sandrone_refs/` and cached `F5TTS_v1_Base` + `vocos-mel-24khz` in `~/.cache/huggingface/hub/`).
