//! Math functions for Phoenix

use phoenix_core::Value;

/// Get absolute value
pub fn math_abs(value: &Value) -> Value {
    match value {
        Value::Integer(i) => Value::from(i.abs()),
        Value::Float(f) => Value::from(f.abs()),
        _ => Value::Null,
    }
}

/// Get minimum of two values
pub fn math_min(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Integer(ai), Value::Integer(bi)) => Value::from(*ai.min(bi)),
        (Value::Float(af), Value::Float(bf)) => Value::from(af.min(*bf)),
        _ => Value::Null,
    }
}

/// Get maximum of two values
pub fn math_max(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Integer(ai), Value::Integer(bi)) => Value::from(*ai.max(bi)),
        (Value::Float(af), Value::Float(bf)) => Value::from(af.max(*bf)),
        _ => Value::Null,
    }
}

/// Round a float to nearest integer
pub fn math_round(value: &Value) -> Value {
    match value {
        Value::Float(f) => Value::from(f.round() as i64),
        Value::Integer(i) => Value::from(*i),
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_math_abs() {
        assert_eq!(math_abs(&Value::from(-42i64)), Value::from(42i64));
        assert_eq!(math_abs(&Value::from(-3.14f64)), Value::from(3.14f64));
    }
    
    #[test]
    fn test_math_min() {
        assert_eq!(math_min(&Value::from(10i64), &Value::from(20i64)), Value::from(10i64));
    }
}
