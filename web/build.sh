#!/usr/bin/env bash
# Builds sql-er's parser and emitters as WebAssembly for the page: writes
# web/pkg/. Needs the wasm32-unknown-unknown target and wasm-bindgen-cli at
# the version in Cargo.toml
# (cargo install wasm-bindgen-cli --version 0.2.130 --locked).
# Then serve web/ (python3 -m http.server 8080 -d web) and open
# http://localhost:8080.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir web/pkg \
    target/wasm32-unknown-unknown/release/sql_er.wasm
# The page's samples
mkdir -p web/samples
cp tests/data/shop.sql mdrepo.sql web/samples/
ls -l web/pkg web/samples
