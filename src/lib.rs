//! 2048 expectimax bot. Board = u64, 16 nibbles, each a tile exponent (0 = empty, 1 = 2, 2 = 4, ...).
//! Cell (r, c) lives at nibble 4*r + c; c = 0 is the leftmost column, r = 0 the top row.
//! Moves: 0 = up, 1 = down, 2 = left, 3 = right.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::OnceLock;

pub type Board = u64;

struct Tables {
    left: Vec<u16>,
    right: Vec<u16>,
    heur: Vec<f32>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut left = vec![0u16; 65536];
        let mut right = vec![0u16; 65536];
        let mut heur = vec![0f32; 65536];
        for row in 0..65536usize {
            let line = unpack_row(row as u16);
            left[row] = pack_row(slide_left(line));
            heur[row] = row_heuristic(line);
        }
        for row in 0..65536usize {
            right[row] = reverse_row(left[reverse_row(row as u16) as usize]);
        }
        Tables { left, right, heur }
    })
}

fn unpack_row(row: u16) -> [u8; 4] {
    [0, 1, 2, 3].map(|i| ((row >> (4 * i)) & 0xF) as u8)
}

fn pack_row(line: [u8; 4]) -> u16 {
    line.iter().enumerate().fold(0, |acc, (i, &v)| acc | (v as u16) << (4 * i))
}

fn reverse_row(row: u16) -> u16 {
    (row >> 12) | ((row >> 4) & 0x00F0) | ((row << 4) & 0x0F00) | (row << 12)
}

fn slide_left(line: [u8; 4]) -> [u8; 4] {
    let mut out = [0u8; 4];
    let mut k = 0;
    let mut can_merge = false;
    for v in line.into_iter().filter(|&v| v != 0) {
        // 15 + 15 would overflow the nibble (65536 + 65536), leave it unmerged.
        if can_merge && out[k - 1] == v && v != 15 {
            out[k - 1] += 1;
            can_merge = false;
        } else {
            out[k] = v;
            k += 1;
            can_merge = true;
        }
    }
    out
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

pub fn transpose(x: Board) -> Board {
    let a1 = x & 0xF0F0_0F0F_F0F0_0F0F;
    let a2 = x & 0x0000_F0F0_0000_F0F0;
    let a3 = x & 0x0F0F_0000_0F0F_0000;
    let a = a1 | (a2 << 12) | (a3 >> 12);
    let b1 = a & 0xFF00_FF00_00FF_00FF;
    let b2 = a & 0x00FF_00FF_0000_0000;
    let b3 = a & 0x0000_0000_FF00_FF00;
    b1 | (b2 >> 24) | (b3 << 24)
}

fn apply_rows(b: Board, table: &[u16]) -> Board {
    (0..4).fold(0, |acc, r| {
        acc | (table[((b >> (16 * r)) & 0xFFFF) as usize] as Board) << (16 * r)
    })
}

pub fn execute_move(b: Board, mv: u8) -> Board {
    let t = tables();
    match mv {
        0 => transpose(apply_rows(transpose(b), &t.left)),
        1 => transpose(apply_rows(transpose(b), &t.right)),
        2 => apply_rows(b, &t.left),
        _ => apply_rows(b, &t.right),
    }
}

fn heur_board(b: Board) -> f32 {
    let t = tables();
    let rows = |x: Board| (0..4).map(|r| t.heur[((x >> (16 * r)) & 0xFFFF) as usize]).sum::<f32>();
    rows(b) + rows(transpose(b))
}

pub fn count_empty(b: Board) -> u32 {
    (0..16).filter(|i| (b >> (4 * i)) & 0xF == 0).count() as u32
}

pub fn max_rank(b: Board) -> u8 {
    (0..16).map(|i| ((b >> (4 * i)) & 0xF) as u8).max().unwrap()
}

fn count_distinct_tiles(b: Board) -> u32 {
    let mask = (0..16).fold(0u16, |m, i| m | 1 << ((b >> (4 * i)) & 0xF));
    (mask >> 1).count_ones() // ignore empty cells
}

#[derive(Default)]
struct MulHasher(u64);
impl Hasher for MulHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!()
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = x.wrapping_mul(0x9E37_79B9_7F4A_7C15);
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
        let open = count_empty(b) as f32; // a legal move always leaves >= 1 empty cell
        let cprob = cprob / open;
        let mut res = 0.0;
        for i in 0..16 {
            if (b >> (4 * i)) & 0xF == 0 {
                let tile = 1u64 << (4 * i);
                res += self.max_node(b | tile, cprob * 0.9) * 0.9;
                res += self.max_node(b | (tile << 1), cprob * 0.1) * 0.1;
            }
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

/// Best move for `b`, or -1 if no move is legal.
pub fn best_move(b: Board) -> i32 {
    let mut search = Search {
        cache: HashMap::default(),
        depth: 0,
        depth_limit: count_distinct_tiles(b).saturating_sub(2).max(3),
    };
    let mut best = (-1, 0.0f32);
    for mv in 0..4u8 {
        let nb = execute_move(b, mv);
        if nb == b {
            continue;
        }
        search.cache.clear();
        let score = search.chance_node(nb, 1.0) + 1e-6;
        if score > best.1 {
            best = (mv as i32, score);
        }
    }
    best.0
}

/// WASM export. JS passes the board as a BigInt.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_best_move(b: u64) -> i32 {
    best_move(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(cells: [u8; 4]) -> Board {
        pack_row(cells) as Board
    }

    #[test]
    fn slides() {
        assert_eq!(slide_left([1, 1, 2, 0]), [2, 2, 0, 0]);
        assert_eq!(slide_left([1, 1, 1, 1]), [2, 2, 0, 0]);
        assert_eq!(slide_left([0, 2, 0, 2]), [3, 0, 0, 0]);
        assert_eq!(slide_left([2, 1, 1, 0]), [2, 2, 0, 0]);
        assert_eq!(slide_left([15, 15, 0, 0]), [15, 15, 0, 0]);
        assert_eq!(execute_move(row([0, 1, 0, 1]), 3), row([0, 0, 0, 2]));
        // top-left 2 moved down lands at bottom-left
        assert_eq!(execute_move(1, 1), 1 << 48);
        let b = 0x0123_4567_89AB_CDEF;
        assert_eq!(transpose(transpose(b)), b);
    }

    /// Plays a full game with seeded random spawns; must reach 2048.
    /// Run with: cargo test --release -- --nocapture
    #[test]
    fn selfplay_reaches_2048() {
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut rng = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut spawn = |b: Board, rng: &mut dyn FnMut() -> u64| {
            let empty: Vec<u32> = (0..16).filter(|i| (b >> (4 * i)) & 0xF == 0).collect();
            let cell = empty[(rng() % empty.len() as u64) as usize];
            let rank = if rng() % 10 == 0 { 2 } else { 1 };
            b | rank << (4 * cell)
        };
        let mut b = spawn(spawn(0, &mut rng), &mut rng);
        let start = std::time::Instant::now();
        let mut moves = 0;
        while max_rank(b) < 11 {
            let mv = best_move(b);
            assert!(mv >= 0, "game over at max tile {}", 1u32 << max_rank(b));
            b = spawn(execute_move(b, mv as u8), &mut rng);
            moves += 1;
        }
        let secs = start.elapsed().as_secs_f64();
        eprintln!("reached 2048 in {moves} moves, {secs:.2}s, {:.1} moves/s", moves as f64 / secs);
    }
}
