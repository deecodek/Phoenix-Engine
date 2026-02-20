//! I/O functions for Phoenix

use phoenix_core::Value;

/// Print a value without newline
pub fn print(value: &Value) {
    print!("{}", value);
}

/// Print a value with newline
pub fn println(value: &Value) {
    println!("{}", value);
}

/// Read a line from stdin
pub fn read_line() -> Value {
    use std::io::{self, BufRead};
    
    let stdin = io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line).unwrap_or(0);
    
    // Remove trailing newline
    let line = line.trim_end_matches('\n').trim_end_matches('\r').to_string();
    Value::from(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_print() {
        let value = Value::from("Hello, World!");
        print(&value); // Should print to stdout
    }
}
