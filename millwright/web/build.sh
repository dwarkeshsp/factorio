#!/bin/sh
# Builds the browser version into web/dist, ready to serve as static files.
set -e
cd "$(dirname "$0")/.."
cargo build --release --lib --target wasm32-unknown-unknown
mkdir -p web/dist/data/plans
cp web/index.html web/bench.html web/dist/
cp target/wasm32-unknown-unknown/release/millwright.wasm web/dist/
if [ ! web/dist/pictures.json -nt assets/art.bin ]; then cargo run --release --example sheets -- web/dist; fi
cp data/parts.json data/changed-numbers.json web/dist/data/
mkdir -p web/dist/data/saves
for f in data/saves/*.json.gz; do gunzip -c "$f" > "web/dist/data/saves/$(basename "$f" .gz)"; done
cp data/plans/*.json web/dist/data/plans/ 2>/dev/null || true
