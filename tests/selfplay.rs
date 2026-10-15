use cheat2048::{Board, best_move, execute_move, max_rank};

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
    let spawn = |b: Board, rng: &mut dyn FnMut() -> u64| {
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
