/// Parse a simple arithmetic expression from a string
pub fn parse_and_eval(input: &str) -> Result<i32, String> {
    let parts: Vec<&str> = input.trim().split_whitespace().collect();
    
    if parts.is_empty() {
        return Err("Empty input".to_string());
    }
    
    if parts.len() == 1 {
        return parts[0].parse::<i32>()
            .map_err(|_| "Invalid number".to_string());
    }
    
    if parts.len() != 3 {
        return Err("Expected format: <num> <op> <num>".to_string());
    }
    
    let left = parts[0].parse::<i32>()
        .map_err(|_| "Invalid left operand".to_string())?;
    let op = parts[1];
    let right = parts[2].parse::<i32>()
        .map_err(|_| "Invalid right operand".to_string())?;
    
    match op {
        "+" => Ok(left + right),
        "-" => Ok(left - right),
        "*" => Ok(left * right),
        "/" => Ok(left / right),
        _ => Err(format!("Unknown operator: {}", op))
    }
}

/// Process a buffer
pub fn process_buffer(data: &[u8]) -> Option<u8> {
    if data.is_empty() {
        return None;
    }
    
    if data[0] == b'X' {
        Some(data[3])
    } else {
        Some(data[0])
    }
}

/// Parse a length-prefixed string
pub fn parse_length_prefixed(data: &[u8]) -> Result<String, String> {
    if data.is_empty() {
        return Err("Empty data".to_string());
    }
    
    let len = data[0] as usize;
    
    if len > 0 && data.len() >= len {
        let s = std::str::from_utf8(&data[1..len + 1])
            .map_err(|_| "Invalid UTF-8".to_string())?;
        Ok(s.to_string())
    } else {
        Err("Invalid length".to_string())
    }
}
