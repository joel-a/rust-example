#!/bin/bash
# Quick script to run OSS-CRS on the rust-example project

set -e

cd "$(dirname "$0")"
cd ../oss-crs

echo "=== Running OSS-CRS on rust-example ==="
echo

# Determine which harness to use (default: fuzz_parse_eval)
HARNESS="${1:-fuzz_parse_eval}"

echo "Using harness: $HARNESS"
echo "Available harnesses:"
echo "  - fuzz_parse_eval (arithmetic expression parser)"
echo "  - fuzz_buffer (buffer processing)"
echo "  - fuzz_length_prefixed (length-prefixed string parsing)"
echo

read -p "Continue with $HARNESS? (y/n) " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    exit 0
fi

echo "Step 1: Prepare (building Docker images)..."
uv run oss-crs prepare --compose-file ./example/crs-bug-finding-codex/compose.yaml

echo
echo "Step 2: Build target with ASAN..."
uv run oss-crs build-target \
  --compose-file ./example/crs-bug-finding-codex/compose.yaml \
  --fuzz-proj-path ./oss-fuzz/projects/rust-example \
  --target-harness "$HARNESS"

echo
echo "Step 3: Run CRS analysis..."
uv run oss-crs run \
  --compose-file ./example/crs-bug-finding-codex/compose.yaml \
  --fuzz-proj-path ./oss-fuzz/projects/rust-example \
  --target-harness "$HARNESS"

echo
echo "=== Run complete! ==="
echo "Check .oss-crs-workdir/crs_compose/*/address/runs/*/meta.json for results"
