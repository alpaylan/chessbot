use std::{
    collections::HashMap,
    io::{BufRead as _, BufReader, Write as _},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

/// A stockfish process used as the perft oracle.
pub struct Stockfish {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Stockfish {
    pub fn spawn() -> Option<Self> {
        let path = std::env::var("STOCKFISH").unwrap_or_else(|_| "stockfish".to_string());
        let mut child = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdin = child.stdin.take()?;
        let stdout = BufReader::new(child.stdout.take()?);
        Some(Stockfish {
            child,
            stdin,
            stdout,
        })
    }

    /// `go perft <depth>` from `fen` after playing `moves`; parses the divide output.
    pub fn perft_divide(
        &mut self,
        fen: &str,
        moves: &[String],
        depth: u32,
    ) -> HashMap<String, u64> {
        if moves.is_empty() {
            writeln!(self.stdin, "position fen {fen}").unwrap();
        } else {
            writeln!(self.stdin, "position fen {fen} moves {}", moves.join(" ")).unwrap();
        }
        writeln!(self.stdin, "go perft {depth}").unwrap();
        self.stdin.flush().unwrap();

        let mut map = HashMap::new();
        let mut line = String::new();
        loop {
            line.clear();
            if self.stdout.read_line(&mut line).unwrap() == 0 {
                break; // process died; return what we have
            }
            let line = line.trim();
            if line.starts_with("Nodes searched") {
                break;
            }
            if let Some((mv, count)) = line.split_once(':') {
                if (4..=5).contains(&mv.len()) {
                    if let Ok(n) = count.trim().parse::<u64>() {
                        map.insert(mv.to_string(), n);
                    }
                }
            }
        }
        map
    }
}

impl Drop for Stockfish {
    fn drop(&mut self) {
        let _ = writeln!(self.stdin, "quit");
        let _ = self.child.wait();
    }
}
