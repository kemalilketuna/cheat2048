use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use crate::board::{Board, count_distinct_tiles, empty_mask, execute_move};
use crate::heuristic::heur_board;

#[derive(Default)]
struct MulHasher(u64);
impl Hasher for MulHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!()
    }
    // splitmix64 finalizer. A bare multiply leaves the low bits depending only on the low cells,
    // and hashbrown picks buckets from the low bits, so similar boards piled into the same buckets.
    fn write_u64(&mut self, mut x: u64) {
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        self.0 = x ^ (x >> 31);
    }
}

const CPROB_THRESH: f32 = 0.0001;
const CACHE_DEPTH_LIMIT: u32 = 15;

struct Search {
    cache: HashMap<Board, (u32, f32), BuildHasherDefault<MulHasher>>,
    depth: u32,
    depth_limit: u32,
}

impl Search {
    fn chance_node(&mut self, b: Board, cprob: f32) -> f32 {
        if cprob < CPROB_THRESH || self.depth >= self.depth_limit {
            return heur_board(b);
        }
        if self.depth < CACHE_DEPTH_LIMIT {
            if let Some(&(d, s)) = self.cache.get(&b) {
                if d <= self.depth {
                    return s;
                }
            }
        }
        let mut empty = empty_mask(b);
        let open = empty.count_ones() as f32; // a legal move always leaves >= 1 empty cell
        let cprob = cprob / open;
        let mut res = 0.0;
        while empty != 0 {
            let tile = empty & empty.wrapping_neg(); // lowest empty cell, as a "2" tile
            empty &= empty - 1;
            res += self.max_node(b | tile, cprob * 0.9) * 0.9;
            res += self.max_node(b | (tile << 1), cprob * 0.1) * 0.1;
        }
        res /= open;
        if self.depth < CACHE_DEPTH_LIMIT {
            self.cache.insert(b, (self.depth, res));
        }
        res
    }

    fn max_node(&mut self, b: Board, cprob: f32) -> f32 {
        self.depth += 1;
        let mut best = 0.0f32;
        for mv in 0..4 {
            let nb = execute_move(b, mv);
            if nb != b {
                best = best.max(self.chance_node(nb, cprob));
            }
        }
        self.depth -= 1;
        best
    }
}

/// Expected value of playing `mv` on `b`, or -1 if the move is illegal.
/// Each top-level move is independent, so callers can score the four moves in parallel.
/// `extra_depth` searches that many plies deeper than the default depth for more accuracy.
pub fn score_move(b: Board, mv: u8, extra_depth: u32) -> f32 {
    let nb = execute_move(b, mv);
    if nb == b {
        return -1.0;
    }
    let mut search = Search {
        cache: HashMap::default(),
        depth: 0,
        depth_limit: count_distinct_tiles(b).saturating_sub(2).max(3) + extra_depth,
    };
    search.chance_node(nb, 1.0) + 1e-6
}

/// Best move for `b`, or -1 if no move is legal.
pub fn best_move(b: Board, extra_depth: u32) -> i32 {
    let scores = [0, 1, 2, 3].map(|mv| score_move(b, mv, extra_depth));
    let (mv, &score) = scores.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1)).unwrap();
    if score < 0.0 { -1 } else { mv as i32 }
}
