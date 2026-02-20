//! Array functions for Phoenix

use phoenix_core::Value;

/// Get the length of an array
pub fn array_len(array: &Value) -> Value {
    match array {
        Value::Array(arr) => Value::from(arr.len() as i64),
        Value::Dict(dict) => Value::from(dict.len() as i64),
        Value::String(s) => Value::from(s.len() as i64),
        _ => Value::from(0i64),
    }
}

/// Push a value onto an array
pub fn array_push(array: &mut Value, value: Value) -> Value {
    match array {
        Value::Array(arr) => {
            arr.push(value);
            Value::from(arr.len() as i64)
        }
        _ => Value::Null,
    }
}

/// Pop a value from an array
pub fn array_pop(array: &mut Value) -> Value {
    match array {
        Value::Array(arr) => arr.pop().unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_array_len() {
        let array = Value::Array(vec![Value::from(1), Value::from(2), Value::from(3)]);
        assert_eq!(array_len(&array), Value::from(3i64));
    }
}
