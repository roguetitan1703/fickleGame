#!/bin/sh
# Build the browser version. Needs: rustup target add wasm32-unknown-unknown
#   ./build-web.sh        web/fickle.wasm (the page)
#   ./build-web.sh prof   also web/fickle-prof.wasm, which times each phase for web/bench.html
set -e
cd "$(dirname "$0")"
cargo build --release -p fickle-web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/fickle_web.wasm web/fickle.wasm
ls -la web/fickle.wasm
if [ "$1" = "prof" ]; then
  cargo build --release -p fickle-web --target wasm32-unknown-unknown --features prof
  cp target/wasm32-unknown-unknown/release/fickle_web.wasm web/fickle-prof.wasm
  ls -la web/fickle-prof.wasm
fi
echo "Now serve the web folder, for example:  python3 -m http.server -d web 8080"
