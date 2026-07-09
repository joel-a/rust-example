## Rust Example Project - Summary

✅ **All files created successfully!**

### Project Structure

```
rust-example/
├── src/
│   ├── lib.rs                      # Buggy library functions
│   └── main.rs                     # Main binary (triggers bugs)
├── fuzz/
│   ├── Cargo.toml
│   └── fuzz_targets/
│       ├── fuzz_parse_eval.rs      # Tests arithmetic parser
│       ├── fuzz_buffer.rs          # Tests buffer processing
│       └── fuzz_length_prefixed.rs # Tests length-prefixed parsing
├── Cargo.toml                      # Main cargo manifest
├── README.md                       # Documentation
├── test.sh                         # Test build script
└── run-crs.sh                      # OSS-CRS runner script

oss-fuzz/projects/rust-example/
├── project.yaml                    # OSS-Fuzz metadata
├── Dockerfile                      # Build container definition
└── build.sh                        # OSS-Fuzz build script
```

### Bugs Included

1. **Division by zero** - `parse_and_eval("100 / 0")`
2. **Integer overflow** - Large number addition/multiplication
3. **Out-of-bounds read** - `process_buffer([b'X'])` with <4 bytes
4. **Buffer over-read** - `parse_length_prefixed([255, ...])` with insufficient data

### Quick Start

#### Option 1: Use the automated script
```bash
cd /panfs/g52-panfs/exp/FY26/AIxCC/jo21372/rust-example
./run-crs.sh fuzz_parse_eval
```

#### Option 2: Manual steps
```bash
cd /panfs/g52-panfs/exp/FY26/AIxCC/jo21372/oss-crs

# 1. Prepare
uv run oss-crs prepare --compose-file ./example/crs-bug-finding-codex/compose.yaml

# 2. Build target
uv run oss-crs build-target \
  --compose-file ./example/crs-bug-finding-codex/compose.yaml \
  --fuzz-proj-path ./oss-fuzz/projects/rust-example \
  --target-harness fuzz_parse_eval

# 3. Run CRS
uv run oss-crs run \
  --compose-file ./example/crs-bug-finding-codex/compose.yaml \
  --fuzz-proj-path ./oss-fuzz/projects/rust-example \
  --target-harness fuzz_parse_eval
```

### Expected Behavior

The CRS (crs-bug-finding-codex with Codex agent) should:
1. ✅ Build the Rust fuzz target with ASAN instrumentation
2. ✅ Analyze the code and generate test cases
3. ✅ Discover crashes from:
   - Division by zero (arithmetic panic)
   - Out-of-bounds access (ASAN violation)
   - Integer overflow (if overflow checks enabled)

### Results Location

After running, check:
```bash
# Find the latest run
ls -lt .oss-crs-workdir/crs_compose/*/address/runs/

# Check meta.json for POV count
cat .oss-crs-workdir/crs_compose/*/address/runs/[LATEST]/meta.json

# Should show:
# "povs": N  (where N > 0 if bugs were found)
# "pov_runs": M (where M > 0 showing tests were executed)
```

### Troubleshooting

If no POVs are found:
1. Check that ASAN is enabled in the build
2. Verify the fuzz target is being built correctly
3. Check logs in `.oss-crs-workdir/crs_compose/*/address/runs/[LATEST]/logs/`
4. Try a different harness (`fuzz_buffer` or `fuzz_length_prefixed`)

### Testing Individual Bugs

To test that crashes are detectable locally:
```bash
cd rust-example
cargo run --release  # Should panic on division by zero
```

---

**Next Steps:** Run `./run-crs.sh` or follow the manual steps above!
