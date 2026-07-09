# Rust Example - Intentionally Buggy Code for Fuzzing

This is a simple Rust project with intentional bugs for testing OSS-CRS bug-finding capabilities.

## Intentional Bugs

The code contains several bugs that ASAN and fuzzing should detect:

1. **Division by zero** in `parse_and_eval()` - Input: `"100 / 0"`
2. **Integer overflow** in addition/multiplication operations - Input: large numbers
3. **Out-of-bounds array access** in `process_buffer()` - Input: `[b'X']` (less than 4 bytes)
4. **Buffer over-read** in `parse_length_prefixed()` - Input: `[255, ...]` with insufficient data

## Project Structure

```
rust-example/
├── src/
│   ├── lib.rs              # Library with buggy functions
│   └── main.rs             # Main binary that triggers bugs
├── fuzz/
│   ├── Cargo.toml
│   └── fuzz_targets/
│       ├── fuzz_parse_eval.rs      # Fuzzer for parse_and_eval
│       ├── fuzz_buffer.rs          # Fuzzer for process_buffer
│       └── fuzz_length_prefixed.rs # Fuzzer for parse_length_prefixed
├── Cargo.toml
└── test.sh                 # Test script

oss-fuzz/projects/rust-example/
├── project.yaml
├── Dockerfile
└── build.sh
```

## Testing Locally

```bash
# Build and run (will panic)
cargo build --release
cargo run --release

# Build fuzz targets
cd fuzz
cargo fuzz build
```

## Running with OSS-CRS

```bash
# From oss-crs directory
cd /panfs/g52-panfs/exp/FY26/AIxCC/jo21372/oss-crs

# Prepare
uv run oss-crs prepare --compose-file ./example/crs-bug-finding-codex/compose.yaml

# Build target with ASAN
uv run oss-crs build-target \
  --compose-file ./example/crs-bug-finding-codex/compose.yaml \
  --fuzz-proj-path ./oss-fuzz/projects/rust-example \
  --target-harness fuzz_parse_eval

# Run CRS to find bugs
uv run oss-crs run \
  --compose-file ./example/crs-bug-finding-codex/compose.yaml \
  --fuzz-proj-path ./oss-fuzz/projects/rust-example \
  --target-harness fuzz_parse_eval
```

## Expected Results

The CRS should discover:
- Division by zero crashes
- Integer overflow (with overflow checks enabled)
- Out-of-bounds memory access (with ASAN)
- Buffer over-reads (with ASAN)

## Fuzz Targets

1. **fuzz_parse_eval**: Tests the arithmetic expression parser
   - Should find division by zero
   - Should find integer overflows

2. **fuzz_buffer**: Tests buffer processing
   - Should find out-of-bounds reads

3. **fuzz_length_prefixed**: Tests length-prefixed string parsing
   - Should find buffer over-reads
