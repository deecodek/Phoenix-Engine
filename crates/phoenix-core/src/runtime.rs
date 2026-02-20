//! Runtime environment for Phoenix VM

use std::collections::HashMap;
use std::sync::Arc;
use crate::types::Value;

/// Runtime environment containing globals and built-in functions
pub struct Runtime {
    /// Global variables
    globals: HashMap<String, Value>,
    /// Built-in functions
    builtins: HashMap<String, Value>,
}

impl Runtime {
    pub fn new() -> Self {
        let mut runtime = Self {
            globals: HashMap::new(),
            builtins: HashMap::new(),
        };
        
        runtime.register_builtins();
        
        runtime
    }
    
    fn register_builtins(&mut self) {
        // Register built-in functions
        // These will be implemented as native functions
        
        // print() - Print a value
        self.builtins.insert(
            "print".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "print".to_string(),
                1,
                vec![],
            ))),
        );
        
        // println() - Print a value with newline
        self.builtins.insert(
            "println".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "println".to_string(),
                1,
                vec![],
            ))),
        );
        
        // len() - Get length of array/string
        self.builtins.insert(
            "len".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "len".to_string(),
                1,
                vec![],
            ))),
        );
        
        // type() - Get type name
        self.builtins.insert(
            "type".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "type".to_string(),
                1,
                vec![],
            ))),
        );
        
        // int() - Convert to integer
        self.builtins.insert(
            "int".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "int".to_string(),
                1,
                vec![],
            ))),
        );
        
        // float() - Convert to float
        self.builtins.insert(
            "float".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "float".to_string(),
                1,
                vec![],
            ))),
        );
        
        // string() - Convert to string
        self.builtins.insert(
            "string".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "string".to_string(),
                1,
                vec![],
            ))),
        );
        
        // array() - Create array
        self.builtins.insert(
            "array".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "array".to_string(),
                0,
                vec![],
            ))),
        );
        
        // exit() - Exit the program
        self.builtins.insert(
            "exit".to_string(),
            Value::Function(Arc::new(crate::types::Function::new(
                "exit".to_string(),
                1,
                vec![],
            ))),
        );
    }
    
    /// Get a global variable
    pub fn get_global(&self, name: &str) -> Option<&Value> {
        self.globals.get(name).or_else(|| self.builtins.get(name))
    }
    
    /// Set a global variable
    pub fn set_global(&mut self, name: String, value: Value) {
        self.globals.insert(name, value);
    }
    
    /// Get a built-in function
    pub fn get_builtin(&self, name: &str) -> Option<&Value> {
        self.builtins.get(name)
    }
    
    /// Check if a global exists
    pub fn has_global(&self, name: &str) -> bool {
        self.globals.contains_key(name) || self.builtins.contains_key(name)
    }
    
    /// Remove a global variable
    pub fn remove_global(&mut self, name: &str) -> Option<Value> {
        self.globals.remove(name)
    }
    
    /// Get all globals (for debugging)
    pub fn globals(&self) -> &HashMap<String, Value> {
        &self.globals
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}
