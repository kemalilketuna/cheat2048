// One worker per top-level move: same search, ~2.7x less wall time. `extra` adds plies (costs 2-3.5x each).
// Moves: 0 = up, 1 = down, 2 = left, 3 = right.
const workers = [0, 1, 2, 3].map(() => new Worker(new URL('worker.js', import.meta.url), { type: 'module' }));

// Not reentrant: await each bestMove before starting the next.
const ask = (w, msg) => new Promise(resolve => {
  w.onmessage = e => resolve(e.data);
  w.postMessage(msg);
});

export async function bestMove(board, extra = 0) {
  const scores = await Promise.all(workers.map((w, mv) => ask(w, { board, mv, extra })));
  const best = Math.max(...scores);
  return best < 0 ? -1 : scores.indexOf(best);
}

// grid: 4 rows of tile values (0 = empty), row 0 = top -> BigInt board.
export const encode = grid =>
  grid.flat().reduce((b, v, i) => b | BigInt(v && Math.log2(v)) << BigInt(4 * i), 0n);
