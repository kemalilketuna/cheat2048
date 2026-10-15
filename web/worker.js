// Scores one top-level move per message: { board: BigInt, mv: 0..3, extra } -> score (-1 if illegal).
// onmessage is set synchronously so messages that arrive while the wasm loads aren't dropped.
const ready = WebAssembly.instantiateStreaming(fetch(new URL('cheat2048.wasm', import.meta.url)))
  .then(r => r.instance.exports);

onmessage = async ({ data: { board, mv, extra } }) => {
  postMessage((await ready).wasm_score_move(board, mv, extra));
};
