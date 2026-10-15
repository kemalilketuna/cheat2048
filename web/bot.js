// One worker per top-level move: same search, ~2.7x less wall time. `extra` adds plies (costs 2-3.5x each).
// Moves: 0 = up, 1 = down, 2 = left, 3 = right.
// Plain script (no modules) so build.sh can inline it into the userscript.
// Workers come from a Blob and get the compiled wasm by message, so this runs on any origin.

const WORKER_SRC = `
let ex;
onmessage = async ({ data }) => {
  if (data.module) ex = (await WebAssembly.instantiate(data.module)).exports;
  else postMessage(ex.wasm_score_move(data.board, data.mv, data.extra));
};`;

async function createBot(wasmBytes) {
  const module = await WebAssembly.compile(wasmBytes);
  const url = URL.createObjectURL(new Blob([WORKER_SRC], { type: 'text/javascript' }));
  const workers = [0, 1, 2, 3].map(() => {
    const w = new Worker(url);
    w.postMessage({ module });
    return w;
  });

  // Not reentrant: await each bestMove before starting the next.
  const ask = (w, msg) => new Promise(resolve => {
    w.onmessage = e => resolve(e.data);
    w.postMessage(msg);
  });

  return {
    async bestMove(board, extra = 0) {
      const scores = await Promise.all(workers.map((w, mv) => ask(w, { board, mv, extra })));
      const best = Math.max(...scores);
      return best < 0 ? -1 : scores.indexOf(best);
    },
  };
}

// grid: 4 rows of tile values (0 = empty), row 0 = top -> BigInt board.
const encode = grid =>
  grid.flat().reduce((b, v, i) => b | BigInt(v && Math.log2(v)) << BigInt(4 * i), 0n);
