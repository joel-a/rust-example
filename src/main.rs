use rust_example::{parse_and_eval, process_buffer, parse_length_prefixed};

fn main() {
    // Test parse_and_eval
    println!("Testing parse_and_eval:");
    match parse_and_eval("10 + 20") {
        Ok(result) => println!("  10 + 20 = {}", result),
        Err(e) => println!("  Error: {}", e),
    }
    
    // This will cause division by zero panic
    println!("\nTesting division by zero (will panic):");
    match parse_and_eval("100 / 0") {
        Ok(result) => println!("  100 / 0 = {}", result),
        Err(e) => println!("  Error: {}", e),
    }
}
