use std::sync::OnceLock;

use crate::board::{Board, transpose, unpack_row};

fn heur_table() -> &'static [f32] {
    static T: OnceLock<Vec<f32>> = OnceLock::new();
    T.get_or_init(|| (0..=u16::MAX).map(|row| row_heuristic(unpack_row(row))).collect())
}

// Weights from nneonneo/2048-ai, tuned by CMA-ES.
fn row_heuristic(line: [u8; 4]) -> f32 {
    const LOST_PENALTY: f32 = 200000.0;
    const MONO_POWER: f32 = 4.0;
    const MONO_WEIGHT: f32 = 47.0;
    const SUM_POWER: f32 = 3.5;
    const SUM_WEIGHT: f32 = 11.0;
    const MERGES_WEIGHT: f32 = 700.0;
    const EMPTY_WEIGHT: f32 = 270.0;

    let mut sum = 0.0;
    let mut empty = 0;
    let mut merges = 0;
    let mut prev = 0;
    let mut counter = 0;
    for &rank in &line {
        sum += (rank as f32).powf(SUM_POWER);
        if rank == 0 {
            empty += 1;
        } else {
            if prev == rank {
                counter += 1;
            } else if counter > 0 {
                merges += 1 + counter;
                counter = 0;
            }
            prev = rank;
        }
    }
    if counter > 0 {
        merges += 1 + counter;
    }

    let (mut mono_left, mut mono_right) = (0.0f32, 0.0f32);
    for i in 1..4 {
        let (a, b) = ((line[i - 1] as f32).powf(MONO_POWER), (line[i] as f32).powf(MONO_POWER));
        if line[i - 1] > line[i] {
            mono_left += a - b;
        } else {
            mono_right += b - a;
        }
    }

    LOST_PENALTY + EMPTY_WEIGHT * empty as f32 + MERGES_WEIGHT * merges as f32
        - MONO_WEIGHT * mono_left.min(mono_right)
        - SUM_WEIGHT * sum
}

pub(crate) fn heur_board(b: Board) -> f32 {
    let t = heur_table();
    let rows = |x: Board| (0..4).map(|r| t[((x >> (16 * r)) & 0xFFFF) as usize]).sum::<f32>();
    rows(b) + rows(transpose(b))
}
