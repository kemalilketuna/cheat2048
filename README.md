# cheat2048

A 2048 bot for **[play2048.co](https://play2048.co)**. It adds a "Bot" button to the page; click it and the bot plays the game for you.

The engine is an expectimax search written in Rust and compiled to WebAssembly. It runs in your browser, with no server involved.

## Try it

It works only on **https://play2048.co**. Use one of these:

| Way | How |
| --- | --- |
| Userscript | Run `./build.sh`, then install `dist/cheat2048.user.js` in Tampermonkey or Violentmonkey. In [DoAnything](https://github.com/kemalilketuna/DoAnything), use [`examples/2048/cheat2048.user.js`](https://github.com/kemalilketuna/DoAnything/tree/main/examples/2048) instead. |
| Bookmarklet | Run `./build.sh`, then make a bookmark whose URL is the content of `dist/bookmarklet.txt`. Click it on play2048.co. |
| Console | Run `./build.sh`, then paste the code from `dist/cheat2048.user.js` into the DevTools console on play2048.co. |

Then click **Bot: off** in the bottom-left corner to start the bot, and click it again to stop it. If you started the bot with the bookmarklet or the console, the page has already loaded, so make one move yourself first. The button says so.

When the game ends, or you reach 2048 and the win dialog opens, the bot waits until you continue.

## How it works

- **Reading the board.** play2048.co draws the board in a worker on an `OffscreenCanvas`, so the board is not in the DOM. On every move the page sends that worker the full game state. The script hooks `Worker.prototype.postMessage` and reads the state from that message (`web/play2048.js`).
- **Choosing a move.** It uses expectimax: the bot's moves are max nodes, and random tile spawns (2 with 90% chance, 4 with 10%) are chance nodes. The search goes deeper when the board has more distinct tiles. It skips unlikely branches and caches positions it has already seen. The board is a `u64` with 4 bits per cell. Moves and the heuristic use precomputed row and column tables. The heuristic weights come from [nneonneo/2048-ai](https://github.com/nneonneo/2048-ai).
- **Running in parallel.** Each of the four top-level moves is scored in its own web worker (`web/bot.js`). The best move is then pressed as an arrow key.

## Build

You need Rust with the `wasm32-unknown-unknown` target, and Node:

```sh
rustup target add wasm32-unknown-unknown
./build.sh
```

This writes `web/cheat2048.wasm`, `dist/cheat2048.user.js` and `dist/bookmarklet.txt`.

## Test and benchmark

```sh
cargo test --release -- --nocapture               # seeded self-play, must reach 2048
cargo run --release --example depth_bench         # native timing per search depth
node web/bench.mjs web/cheat2048.wasm             # WASM timing on fixed late-game boards
```

To compare the worker pool with a single thread in the browser, serve `web/` over http and open `bench.html`.

## Layout

| Path | What it holds |
| --- | --- |
| `src/board.rs` | Board encoding, moves, spawns |
| `src/heuristic.rs` | Board evaluation |
| `src/search.rs` | Expectimax search and the position cache |
| `src/lib.rs` | Public API and the WASM export `wasm_score_move` |
| `web/bot.js` | Loads the WASM into four workers and picks the best move |
| `web/play2048.js` | play2048.co glue: reads the board, presses keys, adds the button |
| `docs/performance.md` | What made the engine faster and what didn't |
| `docs/2048-best-move-algorithms.md` | Background research on 2048 algorithms |
