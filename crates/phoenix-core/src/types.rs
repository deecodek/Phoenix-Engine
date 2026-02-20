//! Runtime value types for the Phoenix VM

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

/// A value in the Phoenix VM
#[derive(Debug, Clone)]
pub enum Value {
    /// 64-bit integer
    Integer(i64),
    /// 64-bit float
    Float(f64),
    /// String value
    String(Arc<String>),
    /// Boolean value
    Boolean(bool),
    /// Null value
    Null,
    /// Array of values
    Array(Vec<Value>),
    /// Associative array (dictionary)
    Dict(HashMap<String, Value>),
    /// Function reference
    Function(Arc<Function>),
    /// Class instance
    Instance(Arc<Instance>),
    /// Class definition
    Class(Arc<Class>),
}

impl Value {
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Boolean(false) => false,
            Value::Integer(0) => false,
            Value::Float(0.0) => false,
            Value::String(s) if s.is_empty() => false,
            Value::Array(a) if a.is_empty() => false,
            Value::Dict(d) if d.is_empty() => false,
            _ => true,
        }
    }
    
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Integer(_) => "int",
            Value::Float(_) => "float",
            Value::String(_) => "string",
            Value::Boolean(_) => "bool",
            Value::Null => "null",
            Value::Array(_) => "array",
            Value::Dict(_) => "array",
            Value::Function(_) => "callable",
            Value::Instance(_) => "object",
            Value::Class(_) => "class",
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Integer(i) => write!(f, "{}", i),
            Value::Float(fl) => write!(f, "{}", fl),
            Value::String(s) => write!(f, "{}", s),
            Value::Boolean(b) => write!(f, "{}", if *b { "true" } else { "false" }),
            Value::Null => write!(f, "null"),
            Value::Array(arr) => {
                write!(f, "[")?;
                for (i, v) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", v)?;
                }
                write!(f, "]")
            }
            Value::Dict(dict) => {
                write!(f, "{{")?;
                for (i, (k, v)) in dict.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", k, v)?;
                }
                write!(f, "}}")
            }
            Value::Function(func) => write!(f, "<fn {}>", func.name),
            Value::Instance(inst) => write!(f, "<{} object>", inst.class.name),
            Value::Class(cls) => write!(f, "<class {}>", cls.name),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Integer(a), Value::Integer(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a.total_cmp(b) == std::cmp::Ordering::Equal,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Boolean(a), Value::Boolean(b)) => a == b,
            (Value::Null, Value::Null) => true,
            (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Dict(a), Value::Dict(b)) => a == b,
            _ => false,
        }
    }
}

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Value::Integer(value)
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Value::Float(value)
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Value::String(Arc::new(value))
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Value::String(Arc::new(value.to_string()))
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Value::Boolean(value)
    }
}

/// A function definition
#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub arity: usize,
    pub bytecode: Vec<u8>,
    pub upvalues: Vec<Value>,
}

impl Function {
    pub fn new(name: String, arity: usize, bytecode: Vec<u8>) -> Self {
        Self {
            name,
            arity,
            bytecode,
            upvalues: Vec::new(),
        }
    }
}

/// A class definition
#[derive(Debug, Clone)]
pub struct Class {
    pub name: String,
    pub properties: HashMap<String, Value>,
    pub methods: HashMap<String, Arc<Function>>,
    pub superclass: Option<Arc<Class>>,
}

impl Class {
    pub fn new(name: String) -> Self {
        Self {
            name,
            properties: HashMap::new(),
            methods: HashMap::new(),
            superclass: None,
        }
    }
}

/// A class instance
#[derive(Debug, Clone)]
pub struct Instance {
    pub class: Arc<Class>,
    pub properties: HashMap<String, Value>,
}

impl Instance {
    pub fn new(class: Arc<Class>) -> Self {
        Self {
            class,
            properties: HashMap::new(),
        }
    }
    
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.properties.get(name)
    }
    
    pub fn set(&mut self, name: String, value: Value) {
        self.properties.insert(name, value);
    }
}

/// Call frame for function invocations
#[derive(Debug, Clone)]
pub struct CallFrame {
    pub function: Arc<Function>,
    pub ip: usize, // Instruction pointer
    pub slot: usize, // Stack slot for return value
}

impl CallFrame {
    pub fn new(function: Arc<Function>, slot: usize) -> Self {
        Self {
            function,
            ip: 0,
            slot,
        }
    }
}
