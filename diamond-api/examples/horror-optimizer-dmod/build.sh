#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${SCRIPT_DIR}"

rustup target add wasm32-unknown-unknown

cargo build --release --target wasm32-unknown-unknown

cp target/wasm32-unknown-unknown/release/horror_optimizer_dmod.wasm mod.wasm

zip -9 horror-optimizer.dmod dmod.json mod.wasm
ls -lh horror-optimizer.dmod
