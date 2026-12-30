#!/bin/sh
# Builds the browser version into web/dist, ready to serve as static files.
set -e
cd "$(dirname "$0")/.."
cargo build --release --lib --target wasm32-unknown-unknown
mkdir -p web/dist/data/plans
cp web/index.html web/bench.html web/dist/
cp target/wasm32-unknown-unknown/release/millwright.wasm assets/art.bin web/dist/
cp data/parts.json data/changed-numbers.json web/dist/data/
mkdir -p web/dist/data/saves
gunzip -c data/saves/hand-321.json.gz > web/dist/data/saves/hand-321.json
cp data/plans/*.json web/dist/data/plans/ 2>/dev/null || true
