use super::uci_parser::{parse_info_line, parse_uci_min};
use super::{ChessEngine, Difficulty, EngineMove, PositionEval, PvLine, Score};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// Lightweight UCI driver for native Stockfish 19 (`Threads 1`, `Hash 16`).
pub struct UciStockfishEngine {
    name: String,
    uci_elo_min: i32,
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl UciStockfishEngine {
    /// Spawn Stockfish and complete the `uci` / `isready` handshake.
    pub fn spawn(binary_path: &Path) -> Result<Self, String> {
        let mut child = Command::new(binary_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn Stockfish at {}: {e}", binary_path.display()))?;

        let stdin = child.stdin.take().ok_or("Stockfish stdin handle unavailable")?;
        let stdout = child.stdout.take().ok_or("Stockfish stdout handle unavailable")?;
        let mut engine = Self {
            name: "Stockfish".to_owned(),
            uci_elo_min: 1320,
            child,
            stdin,
            stdout: BufReader::new(stdout),
        };

        engine.send_line("uci")?;
        let mut line = String::new();
        loop {
            line.clear();
            let n = engine.stdout.read_line(&mut line).map_err(|e| format!("UCI handshake error: {e}"))?;
            if n == 0 {
                return Err("Stockfish closed stdout during UCI handshake".to_owned());
            }
            let trimmed = line.trim();
            if let Some(id_name) = trimmed.strip_prefix("id name ") {
                engine.name = id_name.trim().to_owned();
            } else if trimmed.starts_with("option name UCI_Elo")
                && let Some(min_val) = parse_uci_min(trimmed)
            {
                engine.uci_elo_min = min_val;
            } else if trimmed == "uciok" {
                break;
            }
        }

        engine.send_line("setoption name Threads value 1")?;
        engine.send_line("setoption name Hash value 16")?;
        engine.wait_ready()?;
        Ok(engine)
    }

    fn send_line(&mut self, cmd: &str) -> Result<(), String> {
        writeln!(self.stdin, "{cmd}").map_err(|e| format!("UCI write failed ({cmd}): {e}"))?;
        self.stdin.flush().map_err(|e| format!("UCI flush failed ({cmd}): {e}"))
    }

    fn wait_ready(&mut self) -> Result<(), String> {
        self.send_line("isready")?;
        let mut line = String::new();
        loop {
            line.clear();
            let n = engine_read(&mut self.stdout, &mut line, "readyok")?;
            if n == 0 {
                return Err("Stockfish closed stdout waiting for readyok".to_owned());
            }
            if line.trim() == "readyok" {
                return Ok(());
            }
        }
    }

    fn read_search_until_bestmove(&mut self) -> Result<(String, BTreeMap<usize, PvLine>), String> {
        let mut lines_by_pv: BTreeMap<usize, PvLine> = BTreeMap::new();
        let mut buf = String::new();
        loop {
            buf.clear();
            if engine_read(&mut self.stdout, &mut buf, "search")? == 0 {
                return Err("Stockfish terminated unexpectedly during search".to_owned());
            }
            let trimmed = buf.trim();
            if trimmed.starts_with("info ") {
                if let Some(pv_line) = parse_info_line(trimmed) {
                    lines_by_pv.insert(pv_line.multipv, pv_line);
                }
            } else if let Some(rest) = trimmed.strip_prefix("bestmove ") {
                let best = rest.split_whitespace().next().unwrap_or("(none)").to_owned();
                return Ok((best, lines_by_pv));
            }
        }
    }
}

fn engine_read(stdout: &mut BufReader<ChildStdout>, buf: &mut String, phase: &str) -> Result<usize, String> {
    stdout.read_line(buf).map_err(|e| format!("Failed reading {phase}: {e}"))
}

impl ChessEngine for UciStockfishEngine {
    fn name(&self) -> &str {
        &self.name
    }

    fn evaluate_position(&mut self, fen: &str, depth: u8, multipv: usize) -> Result<PositionEval, String> {
        let multipv = multipv.clamp(1, 5);
        let depth = depth.max(1);
        self.send_line("setoption name UCI_LimitStrength value false")?;
        self.send_line("setoption name Skill Level value 20")?;
        self.send_line(&format!("setoption name MultiPV value {multipv}"))?;
        self.wait_ready()?;
        self.send_line(&format!("position fen {fen}"))?;
        self.send_line(&format!("go depth {depth}"))?;

        let (bestmove, lines_map) = self.read_search_until_bestmove()?;
        let mut lines: Vec<PvLine> = lines_map.into_values().collect();
        if lines.is_empty() && bestmove != "(none)" {
            lines.push(PvLine { multipv: 1, depth, score: Score::Cp(0), pv: vec![bestmove] });
        }
        let max_depth = lines.iter().map(|l| l.depth).max().unwrap_or(depth);
        Ok(PositionEval { depth: max_depth, lines })
    }

    fn best_move(&mut self, fen: &str, difficulty: Difficulty) -> Result<EngineMove, String> {
        self.send_line("setoption name MultiPV value 1")?;
        let go_cmd = match difficulty {
            Difficulty::Beginner => {
                self.send_line("setoption name UCI_LimitStrength value true")?;
                self.send_line(&format!("setoption name UCI_Elo value {}", self.uci_elo_min))?;
                self.send_line("setoption name Skill Level value 0")?;
                "go depth 3 movetime 120"
            }
            Difficulty::Casual => {
                self.send_line("setoption name UCI_LimitStrength value false")?;
                self.send_line("setoption name Skill Level value 5")?;
                "go depth 7 movetime 250"
            }
            Difficulty::Club => {
                self.send_line("setoption name UCI_LimitStrength value false")?;
                self.send_line("setoption name Skill Level value 12")?;
                "go depth 10 movetime 400"
            }
            Difficulty::Master => {
                self.send_line("setoption name UCI_LimitStrength value false")?;
                self.send_line("setoption name Skill Level value 20")?;
                "go depth 13 movetime 600"
            }
        };

        self.wait_ready()?;
        self.send_line(&format!("position fen {fen}"))?;
        self.send_line(go_cmd)?;

        let (uci, lines_map) = self.read_search_until_bestmove()?;
        if uci == "(none)" {
            return Err("No legal move returned by Stockfish".to_owned());
        }
        let top = lines_map.get(&1);
        Ok(EngineMove { uci, score: top.map(|l| l.score), depth: top.map(|l| l.depth).unwrap_or(1) })
    }
}

impl Drop for UciStockfishEngine {
    fn drop(&mut self) {
        let _ = writeln!(self.stdin, "quit");
        let _ = self.stdin.flush();
        if let Ok(None) = self.child.try_wait() {
            std::thread::sleep(std::time::Duration::from_millis(30));
            if let Ok(None) = self.child.try_wait() {
                let _ = self.child.kill();
            }
        }
        let _ = self.child.wait();
    }
}
