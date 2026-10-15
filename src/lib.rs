//! 2048 expectimax bot. See `board` for the board encoding and move numbering.

mod board;
mod heuristic;
mod search;

pub use board::{Board, count_empty, execute_move, max_rank, spawn, transpose};
pub use search::{best_move, score_move};

/// WASM export, one call per top-level move so JS can spread them over workers.
/// JS passes the board as a BigInt. Returns -1 for an illegal move.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_score_move(b: u64, mv: u32, extra_depth: u32) -> f32 {
    score_move(b, mv as u8, extra_depth)
}
