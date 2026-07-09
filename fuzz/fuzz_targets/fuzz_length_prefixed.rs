#![no_main]
use libfuzzer_sys::fuzz_target;
use rust_example::parse_length_prefixed;

fuzz_target!(|data: &[u8]| {
    let _ = parse_length_prefixed(data);
});
