use super::{PvLine, Score};

/// Extract the `min` value from a UCI `option name ... type spin ... min X` line.
pub fn parse_uci_min(option_line: &str) -> Option<i32> {
    let mut tokens = option_line.split_whitespace();
    while let Some(tok) = tokens.next() {
        if tok == "min" {
            return tokens.next()?.parse::<i32>().ok();
        }
    }
    None
}

/// Parse a Stockfish `info ...` line containing `score` and `pv`.
pub fn parse_info_line(line: &str) -> Option<PvLine> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let mut depth: Option<u8> = None;
    let mut multipv: usize = 1;
    let mut score: Option<Score> = None;
    let mut pv: Vec<String> = Vec::new();
    let mut is_bound = false;

    let mut i = 0;
    while i < tokens.len() {
        match tokens[i] {
            "depth" if i + 1 < tokens.len() => {
                depth = tokens[i + 1].parse::<u8>().ok();
                i += 2;
            }
            "multipv" if i + 1 < tokens.len() => {
                multipv = tokens[i + 1].parse::<usize>().unwrap_or(1);
                i += 2;
            }
            "score" if i + 2 < tokens.len() => {
                match tokens[i + 1] {
                    "cp" => {
                        if let Ok(v) = tokens[i + 2].parse::<i32>() {
                            score = Some(Score::Cp(v));
                        }
                        i += 3;
                    }
                    "mate" => {
                        if let Ok(v) = tokens[i + 2].parse::<i32>() {
                            score = Some(Score::Mate(v));
                        }
                        i += 3;
                    }
                    _ => {
                        i += 1;
                    }
                }
                if i < tokens.len() && (tokens[i] == "lowerbound" || tokens[i] == "upperbound") {
                    is_bound = true;
                    i += 1;
                }
            }
            "pv" => {
                pv = tokens[i + 1..].iter().map(|s| (*s).to_owned()).collect();
                break;
            }
            _ => i += 1,
        }
    }

    if is_bound || pv.is_empty() {
        return None;
    }

    Some(PvLine {
        multipv,
        depth: depth?,
        score: score?,
        pv,
    })
}
