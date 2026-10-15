#!/bin/sh
# Builds the wasm and puts it next to the web files. Serve web/ over http to use it.
set -e
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/cheat2048.wasm web/
