#!/bin/sh
# Builds the browser version into web/dist, ready to serve as static files.
set -e
cd "$(dirname "$0")/.."
cargo build --release --lib --target wasm32-unknown-unknown
mkdir -p web/dist/data
cp web/index.html web/dist/
cp target/wasm32-unknown-unknown/release/millwright.wasm web/dist/
cp data/parts.json data/changed-numbers.json web/dist/data/
