//! Trace capture, for replaying a run in the trace debugger.
//!
//! Recording writes two files side by side: `chessanalyzer.db` (structured:
//! spans, fields, stepping) and `chessanalyzer.log` (plain text, greppable, and
//! clickable in VS Code with the Trace Debugger extension).
//!
//! In a test, one line is enough — the guard installs capture and, crucially,
//! flushes when the test ends:
//!
//! ```ignore
//! #[test]
//! fn pinned_piece_is_detected() {
//!     let _trace = chessanalyzer::trace::capture();
//!     let board = Board::initial();
//!     board.checks(Side::White);
//! }
//! ```
//!
//! Then open `chessanalyzer.log`, click the line you care about, and press
//! cmd+alt+enter to open the debugger at that exact moment.
//!
//! Set `CHESS_TRACE_DB` to write somewhere other than `chessanalyzer.db`.

/// Where the trace is written. Relative paths land in the package root, which is
/// the working directory `cargo test` and `cargo run` use.
pub fn db_path() -> String {
    std::env::var("CHESS_TRACE_DB").unwrap_or_else(|_| "chessanalyzer.db".to_string())
}

/// Live capture. Flushes on drop.
///
/// Events are written on a background thread, so a process that exits promptly —
/// exactly what a test binary does — loses whatever hasn't been written yet.
/// Dropping this guard waits for the writer to catch up, so holding it for the
/// body of a test is all that's needed.
pub struct Capture {
    _private: (),
}

impl Drop for Capture {
    fn drop(&mut self) {
        trace_debugger::flush();
    }
}

/// Start capturing into [`db_path`]. Safe to call from every test: the global
/// subscriber is installed by whichever test runs first, and the rest join it.
pub fn capture() -> Capture {
    trace_debugger::init_once(&db_path());
    Capture { _private: () }
}
