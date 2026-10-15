# Performance notes

What we measured, what made the engine faster, and what didn't. The target is the WASM build running in the browser, so WASM numbers decide; native numbers are for profiling.

All numbers are from an Apple Silicon Mac (4 performance + 4 efficiency cores), Node 24 / Chrome 155.

## How to measure

| Tool | What it measures |
|---|---|
| `node web/bench.mjs web/cheat2048.wasm [more.wasm ...]` | WASM, single thread: the four top-level moves on three fixed late-game boards, best of 3. Pass several builds to compare them. Light on the CPU, takes a few seconds. |
| `cargo run --release --example depth_bench` | Native: plays a seeded game to 2048, samples a board every 40 moves, then times the four top-level moves at `extra_depth` 0 and 1. `seq` = all four on one thread, `par` = slowest of the four, i.e. the wall time with one worker per move. |
| `cargo test --release -- --nocapture` | Native self-play to 2048 with a fixed seed; prints moves/s. Also the correctness check. |
| `web/bench.html` (serve `web/` over http) | Browser: worker pool vs single thread, and checks that both pick the same move. |

The bench boards are hand-made late-game positions with many distinct tiles, so they are slower than an average move: the search depth grows with the number of distinct tiles.

## Profiling

macOS ships `sample`, which is enough:

```sh
CARGO_PROFILE_RELEASE_DEBUG=true cargo build --release --example depth_bench
./target/release/examples/depth_bench > /dev/null & sleep 1; sample $! 8 -file sample.txt
# read the "Sort by top of stack" section at the end of sample.txt
```

With LTO almost everything gets inlined into `chance_node`, so the profile only says "the search". To see the split, temporarily put `#[inline(never)]` on the hot functions (`execute_move`, `apply_rows`, `transpose`, `heur_board`, `count_empty`, and small wrappers around the cache `get`/`insert`), profile, then revert.

**Caveat:** `#[inline(never)]` inflates the cost of tiny functions. The profile said `transpose` took 17% of the time, but removing it gained nothing natively, because once inlined it is only a handful of bit operations.

## What made it faster

WASM, single thread, all four top-level moves, `extra_depth = 0` (`web/bench.mjs`):

| Step | Board 0 | Board 1 | Board 2 |
|---|---|---|---|
| Baseline | 106 ms | 661 ms | 594 ms |
| 1. splitmix64 cache hash | 37 ms | 136 ms | 67 ms |
| 2. Column move tables | 33 ms | 126 ms | 63 ms |
| 3. Empty-cell mask | **30 ms** | **115 ms** | **56 ms** |

Native self-play went from 36 to 71 moves/s.

### 1. Cache hash: 3–10× in WASM, 2× native

The first profile had half of the time in the transposition cache (`HashMap` get + insert + rehash):

| Where | Share |
|---|---|
| Cache (get, insert, rehash) | 51% |
| Expectimax loop | 18% |
| `heur_board` | 11% |
| `transpose` | 10% |
| `apply_rows` + `execute_move` | 10% |

The cause was the hash function. It was a bare multiply (`x * 0x9E3779B97F4A7C15`), and the low bits of a product depend only on the low bits of the input, i.e. on the top-left cells. hashbrown picks the bucket from the low bits, so boards that share those cells piled into the same buckets and lookups probed long chains. The fix is the splitmix64 finalizer (two multiplies, three xor-shifts), which mixes every input bit into every output bit.

This doesn't change any search result, only speed. The penalty was much larger in WASM than natively (3–10× vs 2×).

### 2. Column move tables: ~10% in WASM, nothing natively

Up/down moves used to transpose the board twice around a row-table lookup, and `heur_board` transposed once. Now `col(b, c)` reads column `c` straight into a 16-bit row with four shifts, and `up`/`down` tables (`u64` entries, already spread back into column position) apply a whole column in one lookup. A unit test checks these moves against the transpose-based definition.

This costs 1 MB of extra tables and gains nothing natively (11.8 → 11.6 ms in `depth_bench`), but 8–14% in WASM, which is what we ship.

`heur_board` now sums rows and columns in a different order. Float rounding moves slightly, so a few close moves flip: the seeded self-play now reaches 2048 in 941 moves instead of 952.

### 3. Empty-cell mask: ~10% in WASM

`chance_node` used to test all 16 cells. `empty_mask(b)` sets bit `4*i` for each empty cell with three bit operations. The loop then walks only the set bits (`m & -m` is the lowest empty cell, already shaped as a "2" tile), and `count_ones()` gives the number of empty cells. The visiting order is the same, so results are unchanged.

## What didn't help

- **WASM SIMD (`-C target-feature=+simd128`):** no change (102/612/550 ms vs 102/616/558 ms before the work above). The search is random table lookups and cache probes. Nothing in it vectorizes, and WASM has no gather instruction. **AVX2** doesn't apply: WASM can't use it and the target machine is ARM.
- **Pre-sizing the cache (`with_capacity`):** within noise once the hash was fixed. Rehashing had been 5% only because of the collisions.
- **Faster `count_empty`:** 0.4% of the profile on its own. It only came for free as part of the empty-cell mask.

## Parallelism and depth

The four top-level moves are independent, so the page runs one worker per move (`web/bot.js`). Native measurements from before the optimizations above:

| `extra_depth` | Single thread, avg / p90 | 4 workers (slowest move), avg / p90 |
|---|---|---|
| 0 | 24 / 65 ms | 9 / 26 ms |
| 1 | 85 / 322 ms | 32 / 115 ms |
| 2 | 173 / 509 ms | 72 / 249 ms |

- **Speedup:** about 2.7× native and about 2× in Chrome, not 4×, because the slowest move sets the wall time.
- **Cost of a ply:** each extra ply costs 2–3.5×.
- **Default:** `extra_depth` stays at 0. A whole-game strength test at depths 0–2 loaded all cores for too long, so we stopped it. Whether extra depth plays better is still unmeasured.

## Ideas not tried yet

- Replace `HashMap` with a fixed-size direct-mapped table. The cache is now about 12% of the time, so the upside is limited, and lossy replacement would change which positions hit.
- Raise the default `extra_depth` to 1. After the 3–10× speedup it costs about what depth 0 used to.
