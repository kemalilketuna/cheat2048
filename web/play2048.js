// play2048.co glue. The board is drawn on an OffscreenCanvas in a worker, and the page sends that
// worker the full game state on every move: { type: 'call', call: 'update', args: [{ state, board, moveCount }] }
// with board[row][col] = { value } | null. We read the state from there and press arrow keys.
// Expects WASM_B64, createBot and encode to be defined before this file (see build.sh).

(() => {
  let latest = null;
  let onUpdate = () => {};
  const post = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (msg, ...rest) {
    if (msg?.type === 'call' && msg.call === 'update' && msg.args?.[0]?.board) {
      latest = msg.args[0];
      onUpdate();
    }
    return post.call(this, msg, ...rest);
  };

  const nextUpdate = ms => new Promise(resolve => {
    onUpdate = resolve;
    setTimeout(resolve, ms);
  });

  const KEYS = [['ArrowUp', 38], ['ArrowDown', 40], ['ArrowLeft', 37], ['ArrowRight', 39]];
  const press = mv => {
    const [key, keyCode] = KEYS[mv];
    for (const type of ['keydown', 'keyup']) {
      document.dispatchEvent(new KeyboardEvent(type, { key, code: key, keyCode, which: keyCode, bubbles: true }));
    }
  };

  const botReady = createBot(Uint8Array.from(atob(WASM_B64), c => c.charCodeAt(0)));
  let running = false;

  async function run(button) {
    const bot = await botReady;
    // Loaded after the page (console / bookmarklet): no state until the next update, and the
    // page re-sends nothing on resize/focus/visibility, so the player has to make the first move.
    if (!latest) button.textContent = 'Bot: make a move';
    while (running) {
      if (latest) button.textContent = 'Bot: on';
      if (latest?.state !== 'playing') {
        await nextUpdate(500); // game over / win dialog: wait until the player continues
        continue;
      }
      const board = encode(latest.board.map(row => row.map(cell => cell?.value ?? 0)));
      const mv = await bot.bestMove(board);
      if (mv < 0 || !running) break;
      const before = latest.moveCount;
      press(mv);
      // ponytail: if the game drops a key, give up after 1s and recompute/press again
      const deadline = performance.now() + 1000;
      while (running && latest.moveCount === before && performance.now() < deadline) await nextUpdate(100);
    }
    running = false;
    button.textContent = 'Bot: off';
  }

  const addButton = () => {
    const button = document.createElement('button');
    button.dataset.portal = ''; // the site hides `body > :not(#app, [data-portal], ...)`
    button.textContent = 'Bot: off';
    button.style.cssText = 'position:fixed;bottom:16px;left:16px;z-index:99999;padding:8px 14px;border-radius:8px;border:0;background:#8f7a66;color:#fff;font:bold 14px sans-serif;cursor:pointer';
    button.onclick = () => {
      running = !running;
      button.textContent = running ? 'Bot: on' : 'Bot: off';
      if (running) run(button);
    };
    document.body.append(button);
  };
  document.body ? addButton() : addEventListener('DOMContentLoaded', addButton);
})();
