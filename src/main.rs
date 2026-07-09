use rust_example::{parse_and_eval, process_buffer, parse_length_prefixed};

fn main() {
    println!("Testing parse_and_eval:");
    match parse_and_eval("10 + 20") {
        Ok(result) => println!("  10 + 20 = {}", result),
        Err(e) => println!("  Error: {}", e),
    }
    
    println!("\nTesting division:");
    match parse_and_eval("100 / 0") {
        Ok(result) => println!("  100 / 0 = {}", result),
        Err(e) => println!("  Error: {}", e),
    }
}
