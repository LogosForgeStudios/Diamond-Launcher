#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "=== Building gyro-dmod for wasm32-unknown-unknown ==="
cargo build --target wasm32-unknown-unknown --release

WASM_OUT="$SCRIPT_DIR/target/wasm32-unknown-unknown/release/gyro_dmod.wasm"
if [ ! -f "$WASM_OUT" ]; then
    WASM_OUT="$SCRIPT_DIR/../../target/wasm32-unknown-unknown/release/gyro_dmod.wasm"
fi

cp "$WASM_OUT" "$SCRIPT_DIR/mod.wasm"

echo "=== Packaging gyro.dmod ==="
rm -f "$SCRIPT_DIR/gyro.dmod"
zip -j "$SCRIPT_DIR/gyro.dmod" "$SCRIPT_DIR/dmod.json" "$SCRIPT_DIR/mod.wasm"

echo "=== Built gyro.dmod successfully! ==="
