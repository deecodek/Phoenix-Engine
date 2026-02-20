//! String functions for Phoenix

use phoenix_core::Value;

/// Get the length of a string
pub fn string_len(value: &Value) -> Value {
    match value {
        Value::String(s) => Value::from(s.len() as i64),
        _ => Value::from(0i64),
    }
}

/// Concatenate two strings
pub fn string_concat(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::String(s1), Value::String(s2)) => {
            Value::from(format!("{}{}", s1, s2))
        }
        _ => Value::from(format!("{}{}", a, b)),
    }
}

/// Get a substring
pub fn string_substring(value: &Value, start: i64, length: Option<i64>) -> Value {
    match value {
        Value::String(s) => {
            let start = start as usize;
            let len = length.map(|l| l as usize).unwrap_or(s.len() - start);
            
            if start >= s.len() {
                return Value::from("");
            }
            
            let end = (start + len).min(s.len());
            Value::from(s[start..end].to_string())
        }
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_string_concat() {
        let a = Value::from("Hello, ");
        let b = Value::from("World!");
        assert_eq!(string_concat(&a, &b), Value::from("Hello, World!"));
    }
}
