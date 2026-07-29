//! Records a trace of move generation so it can be replayed in the debugger.
//!
//!     cargo test --test trace_capture
//!
//! That writes `chessanalyzer.db` and `chessanalyzer.log` in the project root.
//! Open the log in VS Code (with the Trace Debugger extension): lines are
//! coloured by level, F12 jumps to the source that printed them, and
//! cmd+alt+enter opens the debugger at that exact moment — call stack, board
//! state, and all — where you can also step *backwards*.
use chessanalyzer::board::{Board, Side};

#[test]
fn record_check_detection() {
    // One line: installs capture, and flushes when the test ends.
    let _trace = chessanalyzer::trace::capture();

    let board = Board::initial();
    let _ = board.checks(Side::White);
}

#[test]
fn record_move_generation() {
    let _trace = chessanalyzer::trace::capture();

    let board = Board::initial();
    let _ = board.generate_all_moves(Side::White);
}
