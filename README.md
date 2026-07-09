# Rust Example - Fuzzing Test Project

This is a simple Rust project for testing OSS-CRS capabilities.

## Project Structure

```
rust-example/
├── src/
│   ├── lib.rs              # Library functions
│   └── main.rs             # Main binary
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
# Build and run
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

# Run CRS to analyze code
uv run oss-crs run \
  --compose-file ./example/crs-bug-finding-codex/compose.yaml \
  --fuzz-proj-path ./oss-fuzz/projects/rust-example \
  --target-harness fuzz_parse_eval
```

## Fuzz Targets

1. **fuzz_parse_eval**: Tests the arithmetic expression parser
2. **fuzz_buffer**: Tests buffer processing
3. **fuzz_length_prefixed**: Tests length-prefixed string parsing
