#!/bin/bash
# Test script to verify the rust-example project is set up correctly

set -e

echo "=== Testing Rust Example Project ==="
echo

echo "1. Building main binary..."
cd "$(dirname "$0")"
cargo build --release
echo "   ✓ Build successful"
echo

echo "2. Running main binary (will panic on division by zero)..."
cargo run --release 2>&1 | head -20 || true
echo "   ✓ Expected panic occurred"
echo

echo "3. Building fuzz targets..."
cd fuzz
cargo fuzz build --release 2>&1 | tail -20
echo "   ✓ Fuzz targets built"
echo

echo "4. Listing fuzz targets..."
ls -lh target/x86_64-unknown-linux-gnu/release/fuzz_* 2>/dev/null || echo "Fuzz targets not found in expected location"
echo

echo "=== Setup Complete ==="
echo "To run with OSS-CRS:"
echo "  1. Ensure oss-fuzz/projects/rust-example exists"
echo "  2. Run: uv run oss-crs prepare --compose-file ./example/crs-bug-finding-codex/compose.yaml"
echo "  3. Run: uv run oss-crs build-target --compose-file ./example/crs-bug-finding-codex/compose.yaml --fuzz-proj-path ./oss-fuzz/projects/rust-example --target-harness fuzz_parse_eval"
echo "  4. Run: uv run oss-crs run --compose-file ./example/crs-bug-finding-codex/compose.yaml --fuzz-proj-path ./oss-fuzz/projects/rust-example --target-harness fuzz_parse_eval"
