#!/bin/sh
# Builds the wasm, copies it next to the web files (serve web/ over http for bench.html), and bundles:
#   dist/cheat2048.user.js  install in Tampermonkey, or paste into the play2048.co console
#   dist/bookmarklet.txt    paste as a bookmark's URL, click it on play2048.co
set -e
cargo build --release --target wasm32-unknown-unknown
WASM=target/wasm32-unknown-unknown/release/cheat2048.wasm
cp "$WASM" web/
mkdir -p dist
{
  echo '(() => {'
  echo 'if (window.__cheat2048) return; window.__cheat2048 = true;'
  printf 'const WASM_B64 = "%s";\n' "$(base64 < "$WASM" | tr -d '\n')"
  cat web/bot.js web/play2048.js
  echo '})();'
} > dist/bundle.js
{
  cat <<'EOF'
// ==UserScript==
// @name         cheat2048
// @description  Expectimax 2048 bot (Rust/WASM) for play2048.co
// @match        https://play2048.co/*
// @run-at       document-start
// @grant        none
// ==/UserScript==
EOF
  cat dist/bundle.js
} > dist/cheat2048.user.js
node -e 'const fs = require("fs"); fs.writeFileSync("dist/bookmarklet.txt", "javascript:" + encodeURIComponent(fs.readFileSync("dist/bundle.js", "utf8")))'
rm dist/bundle.js
