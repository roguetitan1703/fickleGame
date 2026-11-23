#!/bin/sh
# Build the browser version. Needs: rustup target add wasm32-unknown-unknown
set -e
cd "$(dirname "$0")"
cargo build --release -p fickle-web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/fickle_web.wasm web/fickle.wasm
ls -la web/fickle.wasm
echo "Now serve the web folder, for example:  python3 -m http.server -d web 8080"
