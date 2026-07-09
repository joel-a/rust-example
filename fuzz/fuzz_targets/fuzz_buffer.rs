#![no_main]
use libfuzzer_sys::fuzz_target;
use rust_example::process_buffer;

fuzz_target!(|data: &[u8]| {
    let _ = process_buffer(data);
});
