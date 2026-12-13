use super::{ChessEngine, fallback, uci};
use std::path::PathBuf;

/// Locate a Stockfish binary via env override, standard Linux paths, or PATH.
pub fn find_stockfish_binary() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("SANDRONE_STOCKFISH_PATH") {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return Some(p);
        }
    }

    for candidate in ["/usr/sbin/stockfish", "/usr/bin/stockfish", "/usr/local/bin/stockfish"] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Some(p);
        }
    }

    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let p = dir.join("stockfish");
            if p.is_file() {
                return Some(p);
            }
        }
    }

    None
}

/// Instantiate native Stockfish 19 over UCI in lightweight mode, or fall back to pure Rust.
pub fn create_default_engine() -> Box<dyn ChessEngine> {
    if let Some(path) = find_stockfish_binary()
        && let Ok(engine) = uci::UciStockfishEngine::spawn(&path)
    {
        return Box::new(engine);
    }
    Box::new(fallback::FallbackEngine::new())
}
