//! Board = u64, 16 nibbles, each a tile exponent (0 = empty, 1 = 2, 2 = 4, ...).
//! Cell (r, c) lives at nibble 4*r + c; c = 0 is the leftmost column, r = 0 the top row.
//! Moves: 0 = up, 1 = down, 2 = left, 3 = right.

use std::sync::OnceLock;

pub type Board = u64;

struct MoveTables {
    left: Vec<u16>,
    right: Vec<u16>,
}

fn move_tables() -> &'static MoveTables {
    static T: OnceLock<MoveTables> = OnceLock::new();
    T.get_or_init(|| {
        let left: Vec<u16> = (0..=u16::MAX).map(|row| pack_row(slide_left(unpack_row(row)))).collect();
        let right = (0..=u16::MAX).map(|row| reverse_row(left[reverse_row(row) as usize])).collect();
        MoveTables { left, right }
    })
}

pub(crate) fn unpack_row(row: u16) -> [u8; 4] {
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
    let t = move_tables();
    match mv {
        0 => transpose(apply_rows(transpose(b), &t.left)),
        1 => transpose(apply_rows(transpose(b), &t.right)),
        2 => apply_rows(b, &t.left),
        _ => apply_rows(b, &t.right),
    }
}

pub fn count_empty(b: Board) -> u32 {
    (0..16).filter(|i| (b >> (4 * i)) & 0xF == 0).count() as u32
}

pub fn max_rank(b: Board) -> u8 {
    (0..16).map(|i| ((b >> (4 * i)) & 0xF) as u8).max().unwrap()
}

/// Spawns a tile like the real game (2 at 90%, 4 at 10%) using one random u64. Board must have an empty cell.
pub fn spawn(b: Board, rand: u64) -> Board {
    let empty: Vec<u32> = (0..16).filter(|i| (b >> (4 * i)) & 0xF == 0).collect();
    let cell = empty[(rand % empty.len() as u64) as usize];
    let rank = if (rand >> 32) % 10 == 0 { 2 } else { 1 };
    b | rank << (4 * cell)
}

pub(crate) fn count_distinct_tiles(b: Board) -> u32 {
    let mask = (0..16).fold(0u16, |m, i| m | 1 << ((b >> (4 * i)) & 0xF));
    (mask >> 1).count_ones() // ignore empty cells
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
}
