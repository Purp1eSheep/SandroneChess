# 桑多涅的西洋棋指導室 — Sandrone Chess Coach

Native Rust Standard Chess desktop application (`eframe` / `egui` + `shakmaty` + Stockfish 19 UCI) coached by **Sandrone (桑多涅 · 愚人眾執行官第七席「木偶」)** in Traditional Chinese.

## Features
- **Interactive Move Coaching**: Every move is evaluated in real time by Stockfish 19 (with a pure-Rust alpha-beta + quiescence fallback) and judged as **推薦走法 (`Encouraged`)** or **不建議 (`Discouraged`)** with up to 3 concrete tactical/positional reasons in Traditional Chinese.
- **Pause-on-Discouraged Learning Loop**: Mistakes and blunders pause play with red/green board arrows and **悔棋重走 (Retry)** vs **堅持這步 (Play Anyway)** controls.
- **Official Sandrone Assets & Voice Cloning**: Uses official Genshin Impact Wiki portraits and Mandarin voicelines cloned from Sandrone's official Chinese VA (洪海天) via `F5TTS_v1_Base`.
- **Theme**: Chess.com Traditional Chinese dark-charcoal (`#262522`/`#302E2B`) & Tournament Green (`#769656`/`#EEEED2`) styling.

## Quick Start
```bash
RUSTFLAGS="-D warnings" cargo test --all-targets
RUSTFLAGS="-D warnings" cargo run --release
```

Automated GUI verification screenshots (`01..06_*.png` + `evidence_report.json`):
```bash
./target/release/sandrone-chess --demo-dir ./verification_artifacts
```

## Documentation
- [AGENTS.md](AGENTS.md) — Architecture, module index, and developer/agent quick reference.
- [assets/SOURCES.md](assets/SOURCES.md) — Verified provenance URLs, SHA-256 hashes, and voice-cloning parameters.
- [VERIFICATION_REPORT.md](VERIFICATION_REPORT.md) — Evidence-backed verification report.
