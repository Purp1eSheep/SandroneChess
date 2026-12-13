# Verification Report — Sandrone Chess Coach

Verified on `2026-12-13` in `/home/purplesheep/Projects/chess`.

## 1. Compiler, Linter & Release Build

| Check | Command | Result |
| :--- | :--- | :--- |
| Clippy (zero warnings) | `RUSTFLAGS="-D warnings" cargo clippy --all-targets -- -D warnings` | Passed (0 warnings) |
| Integration Tests | `RUSTFLAGS="-D warnings" cargo test --all-targets` | Passed (`7 passed; 0 failed` in 1.16s) |
| Release Binary | `RUSTFLAGS="-D warnings" cargo build --release` | Passed (`target/release/sandrone-chess`) |

## 2. Integration Test Suite (`tests/integration_tests.rs`)

All 7 tests passed without skipped or relaxed assertions:

1. `stockfish_19_uci_handshake_and_mate_in_one`: Verified `/usr/sbin/stockfish` (`Stockfish 19`) UCI handshake, `Score::Mate(1)`, and `h5f7` mate-in-1 detection.
2. `fallback_engine_solves_mate_in_one`: Verified `FallbackEngine` alpha-beta + quiescence search detects `h5f7` mate-in-1.
3. `coach_encourages_e4_opening_and_castling`: Verified `1.e4` and `O-O` (`e1g1`) produce `VerdictKind::Encouraged`, `SandroneMood::Pleased`, and castling/center-control reasons in Traditional Chinese.
4. `coach_discourages_hanging_queen_missed_mate_and_fools_mate`: Verified `Qxe5??` (`cp_loss > 400`), missed mate (`a2a3` -> `discouraged_missed_mate`), and Fool's Mate (`g2g4` -> `discouraged_allowed_mate`) trigger `VerdictKind::Discouraged` + `MoveTier::Blunder`.
5. `sandrone_voicelines_and_mp3_assets_are_valid`: Decoded all 17 embedded `assets/audio/*.mp3` files via `rodio`, verified sample rate/channel count and non-silent audio peak (`peak > 100`), and verified in-character Traditional Chinese dialogue text.
6. `sandrone_portrait_assets_are_valid_pngs`: Verified `assets/portraits/sandrone_{neutral,pleased,annoyed}.png` are distinct `>=128x128` PNG images (`256x256 RGBA`) with valid PNG headers.
7. `headless_multi_round_coach_and_retry_flow`: Verified `EngineWorker` + `GameState` full lifecycle: `1.e4` (`Encouraged`) -> `Ke2??` (`AwaitingDiscouragedDecision`) -> `retry_discouraged_move` -> recommended move (`Encouraged`) -> Scholar's Mate `Qxf7#` (`GameOver(WhiteWins)`).

## 3. Official Portrait & Voice-Cloning Assets

- **Portraits**: Verified 3 official Genshin Impact Wiki PNGs (`256x256 RGBA`) in `assets/portraits/`. See [`assets/SOURCES.md`](assets/SOURCES.md) for SHA-256 hashes.
- **Voice-Cloned Audio**: Synthesized all 17 MP3s (`assets/audio/*.mp3`) using `F5TTS_v1_Base` (`nfe_step=16`, `seed=42`, `128 kbps`) conditioned on Sandrone's official Chinese VA (洪海天) clips (`About the Stellar Linchpin`, `Chat - Piano`, `Good Night`). Mean loudness `-18.5 dB` to `-15.5 dB`, duration `4.129s` to `8.481s`.

## 4. Automated Live GUI Walkthrough (`--demo-dir ./verification_artifacts`)

Executed `./target/release/sandrone-chess --demo-dir ./verification_artifacts` against `Stockfish 19`, producing `01..06_*.png` and [`verification_artifacts/evidence_report.json`](verification_artifacts/evidence_report.json):

| Step | Screenshot | Phase | Eval (White) | Mood / Voiceline | Verdict / Tier |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | `01_opening_start.png` | `PlayerTurn` | `+0.20` | `Neutral` / `greeting` | — |
| 2 | `02_encouraged_e4.png` | `PlayerTurn` | `+0.30` | `Pleased` / `encouraged_best` | `Encouraged` · `Best` (`cp_loss: 0`) |
| 3 | `03_discouraged_blunder_paused.png` | `AwaitingDiscouragedDecision` | `-7.89` | `Annoyed` / `discouraged_blunder` | `Discouraged` · `Blunder` (`Ba6??`, `cp_loss: 832`, best: `d4`) |
| 4 | `04_retry_and_encouraged.png` | `PlayerTurn` | `+0.38` | `Pleased` / `encouraged_best` | `Encouraged` · `Best` (`d4`, `cp_loss: 0`) |
| 5 | `05_hint_midgame.png` | `PlayerTurn` | `+0.38` | `Neutral` / `hint` | Hint arrow for `d4` |
| 6 | `06_checkmate_endgame.png` | `GameOver` | `M0` | `Pleased` / `win` | `Encouraged` · `Best` (`Qxf7#`) |
