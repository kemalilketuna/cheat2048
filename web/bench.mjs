// Times the wasm on three fixed late-game boards (all four top-level moves, single thread,
// best of 3). Pass several .wasm files to compare builds.
// Usage: node web/bench.mjs web/cheat2048.wasm [other.wasm ...]
import { readFileSync } from 'node:fs';

const boards = [
  [[1024, 512, 256, 128], [8, 16, 32, 64], [4, 2, 0, 0], [2, 0, 0, 0]],
  [[2048, 1024, 256, 64], [4, 32, 128, 16], [2, 8, 4, 2], [0, 2, 0, 0]],
  [[4096, 2048, 512, 128], [16, 64, 256, 32], [8, 4, 16, 2], [2, 0, 4, 0]],
].map(g => g.flat().reduce((b, v, i) => b | BigInt(v && Math.log2(v)) << BigInt(4 * i), 0n));

for (const file of process.argv.slice(2)) {
  const { instance } = await WebAssembly.instantiate(readFileSync(file));
  const score = instance.exports.wasm_score_move;
  score(boards[0], 0, 0); // build the lookup tables
  const times = boards.map(b => {
    let best = Infinity;
    for (let r = 0; r < 3; r++) {
      const t = performance.now();
      for (let mv = 0; mv < 4; mv++) score(b, mv, 0);
      best = Math.min(best, performance.now() - t);
    }
    return `${best.toFixed(0).padStart(4)} ms`;
  });
  console.log(file.split('/').pop().padEnd(20), times.join('  '));
}
