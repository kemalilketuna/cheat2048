//! What does each extra search ply cost? Samples boards from a seeded game, then times
//! the four top-level moves. "seq" = all four on one thread, "par" = slowest of the four,
//! i.e. the wall time with one worker per move.
//! Run with: cargo run --release --example depth_bench

use std::time::Instant;

use cheat2048::{best_move, execute_move, max_rank, score_move, spawn};

fn main() {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut rng = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut b = spawn(spawn(0, rng()), rng());
    let mut boards = vec![];
    for i in 0.. {
        let mv = best_move(b, 0);
        if mv < 0 || max_rank(b) >= 11 {
            break;
        }
        if i % 40 == 0 {
            boards.push(b);
        }
        b = spawn(execute_move(b, mv as u8), rng());
    }
    println!("{} boards sampled", boards.len());

    for extra in 0..=1 {
        let (mut seq, mut par) = (vec![], vec![]);
        for &b in &boards {
            let times = [0, 1, 2, 3].map(|mv| {
                let t = Instant::now();
                score_move(b, mv, extra);
                t.elapsed().as_secs_f64() * 1000.0
            });
            seq.push(times.iter().sum::<f64>());
            par.push(times.iter().cloned().fold(0.0, f64::max));
        }
        let stats = |v: &mut Vec<f64>| {
            v.sort_by(f64::total_cmp);
            let avg = v.iter().sum::<f64>() / v.len() as f64;
            format!("avg {avg:7.1}  p90 {:7.1}  max {:7.1}", v[v.len() * 9 / 10], v[v.len() - 1])
        };
        println!("extra {extra}  seq ms: {}  |  par ms: {}", stats(&mut seq), stats(&mut par));
    }
}
