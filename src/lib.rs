// Library with intentional bugs for fuzzing

/// Parse a simple arithmetic expression from a string
/// Bug 1: Buffer overflow on large numbers
/// Bug 2: Panic on division by zero
/// Bug 3: Integer overflow on multiplication
pub fn parse_and_eval(input: &str) -> Result<i32, String> {
    let parts: Vec<&str> = input.trim().split_whitespace().collect();
    
    if parts.is_empty() {
        return Err("Empty input".to_string());
    }
    
    // Bug 1: Unbounded string to number conversion can overflow
    if parts.len() == 1 {
        return parts[0].parse::<i32>()
            .map_err(|_| "Invalid number".to_string());
    }
    
    if parts.len() != 3 {
        return Err("Expected format: <num> <op> <num>".to_string());
    }
    
    // Bug 2: Can cause panic with out-of-bounds access if malformed
    let left = parts[0].parse::<i32>()
        .map_err(|_| "Invalid left operand".to_string())?;
    let op = parts[1];
    let right = parts[2].parse::<i32>()
        .map_err(|_| "Invalid right operand".to_string())?;
    
    match op {
        "+" => {
            // Bug 3: Integer overflow not checked
            Ok(left + right)
        }
        "-" => Ok(left - right),
        "*" => {
            // Bug 4: Multiplication overflow
            Ok(left * right)
        }
        "/" => {
            // Bug 5: Division by zero!
            Ok(left / right)
        }
        _ => Err(format!("Unknown operator: {}", op))
    }
}

/// Process a buffer with bounds checking bug
/// Bug 6: Out-of-bounds access
pub fn process_buffer(data: &[u8]) -> Option<u8> {
    if data.is_empty() {
        return None;
    }
    
    // Bug: assumes data.len() >= 4 without checking
    if data[0] == b'X' {
        // Intentional out-of-bounds read
        Some(data[3])
    } else {
        Some(data[0])
    }
}

/// Parse a length-prefixed string
/// Bug 7: Integer underflow and out-of-bounds
pub fn parse_length_prefixed(data: &[u8]) -> Result<String, String> {
    if data.is_empty() {
        return Err("Empty data".to_string());
    }
    
    let len = data[0] as usize;
    
    // Bug: no bounds check - can read past end of buffer
    if len > 0 && data.len() >= len {
        let s = std::str::from_utf8(&data[1..len + 1])
            .map_err(|_| "Invalid UTF-8".to_string())?;
        Ok(s.to_string())
    } else {
        Err("Invalid length".to_string())
    }
}
