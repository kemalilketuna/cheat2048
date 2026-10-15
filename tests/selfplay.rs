use cheat2048::{best_move, execute_move, max_rank, spawn};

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
    let mut b = spawn(spawn(0, rng()), rng());
    let start = std::time::Instant::now();
    let mut moves = 0;
    while max_rank(b) < 11 {
        let mv = best_move(b, 0);
        assert!(mv >= 0, "game over at max tile {}", 1u32 << max_rank(b));
        b = spawn(execute_move(b, mv as u8), rng());
        moves += 1;
    }
    let secs = start.elapsed().as_secs_f64();
    eprintln!("reached 2048 in {moves} moves, {secs:.2}s, {:.1} moves/s", moves as f64 / secs);
}
