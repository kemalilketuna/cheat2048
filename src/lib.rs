//! 2048 expectimax bot. See `board` for the board encoding and move numbering.

mod board;
mod heuristic;
mod search;

pub use board::{Board, count_empty, execute_move, max_rank, transpose};
pub use search::best_move;

/// WASM export. JS passes the board as a BigInt.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_best_move(b: u64) -> i32 {
    best_move(b)
}
