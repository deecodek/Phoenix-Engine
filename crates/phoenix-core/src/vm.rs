//! Virtual Machine for executing Phoenix bytecode

use std::sync::Arc;
use phoenix_compiler::bytecode::{Bytecode, Constant, Instruction, OpCode};
use crate::types::{Value, Function, CallFrame};
use crate::runtime::Runtime;

/// Virtual Machine execution errors
#[derive(Debug)]
pub enum VMError {
    StackOverflow,
    StackUnderflow,
    DivisionByZero,
    InvalidOperation(String),
    RuntimeError(String),
    UndefinedVariable(String),
    UndefinedFunction(String),
    NotCallable(String),
    IndexOutOfBounds(usize),
}

impl std::fmt::Display for VMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VMError::StackOverflow => write!(f, "Stack overflow"),
            VMError::StackUnderflow => write!(f, "Stack underflow"),
            VMError::DivisionByZero => write!(f, "Division by zero"),
            VMError::InvalidOperation(msg) => write!(f, "Invalid operation: {}", msg),
            VMError::RuntimeError(msg) => write!(f, "Runtime error: {}", msg),
            VMError::UndefinedVariable(name) => write!(f, "Undefined variable: {}", name),
            VMError::UndefinedFunction(name) => write!(f, "Undefined function: {}", name),
            VMError::NotCallable(name) => write!(f, "Not callable: {}", name),
            VMError::IndexOutOfBounds(idx) => write!(f, "Index out of bounds: {}", idx),
        }
    }
}

pub type VMResult<T> = Result<T, VMError>;

/// The Phoenix Virtual Machine
pub struct VirtualMachine {
    /// Value stack
    stack: Vec<Value>,
    /// Call frames
    frames: Vec<CallFrame>,
    /// Current bytecode
    bytecode: Option<Arc<Bytecode>>,
    /// Runtime environment
    runtime: Runtime,
    /// Local variables for current scope
    locals: Vec<Value>,
}

impl VirtualMachine {
    /// Create a new VM instance
    pub fn new() -> Self {
        Self {
            stack: Vec::with_capacity(256),
            frames: Vec::new(),
            bytecode: None,
            runtime: Runtime::new(),
            locals: Vec::new(),
        }
    }
    
    /// Run bytecode
    pub fn run(&mut self, bytecode: Bytecode) -> VMResult<Option<Value>> {
        self.bytecode = Some(Arc::new(bytecode));
        self.stack.clear();
        self.frames.clear();
        self.locals.clear();
        
        // Create initial call frame for the script
        let main_function = Arc::new(Function::new("<main>".to_string(), 0, vec![]));
        self.frames.push(CallFrame::new(main_function, 0));
        
        self.execute()
    }
    
    /// Execute the current bytecode
    fn execute(&mut self) -> VMResult<Option<Value>> {
        loop {
            let instruction = self.fetch();
            
            match instruction.opcode {
                OpCode::Push => {
                    let value = instruction.operand.unwrap_or(0);
                    self.stack.push(Value::Integer(value as i64));
                }
                
                OpCode::Pop => {
                    self.pop()?;
                }
                
                OpCode::Dup => {
                    let value = self.peek(0)?.clone();
                    self.stack.push(value);
                }
                
                OpCode::Swap => {
                    let a = self.pop()?;
                    let b = self.pop()?;
                    self.stack.push(a);
                    self.stack.push(b);
                }
                
                OpCode::LoadLocal => {
                    let index = instruction.operand.unwrap_or(0) as usize;
                    let value = self.locals.get(index).cloned().unwrap_or(Value::Null);
                    self.stack.push(value);
                }
                
                OpCode::StoreLocal => {
                    let index = instruction.operand.unwrap_or(0) as usize;
                    let value = self.pop()?;
                    
                    // Extend locals if needed
                    while self.locals.len() <= index {
                        self.locals.push(Value::Null);
                    }
                    self.locals[index] = value;
                }
                
                OpCode::LoadGlobal => {
                    let index = instruction.operand.unwrap_or(0) as usize;
                    // For now, use index as a simple lookup
                    let name = format!("global_{}", index);
                    let value = self.runtime.get_global(&name).cloned().unwrap_or(Value::Null);
                    self.stack.push(value);
                }
                
                OpCode::StoreGlobal => {
                    let index = instruction.operand.unwrap_or(0) as usize;
                    let value = self.pop()?;
                    let name = format!("global_{}", index);
                    self.runtime.set_global(name, value);
                }
                
                OpCode::LoadConst => {
                    let index = instruction.operand.unwrap_or(0) as usize;
                    let bytecode = self.bytecode.as_ref().unwrap();
                    let constant = bytecode.constants.get(index).ok_or_else(|| {
                        VMError::InvalidOperation(format!("Invalid constant index: {}", index))
                    })?;
                    
                    let value = match constant {
                        Constant::Integer(i) => Value::Integer(*i),
                        Constant::Float(f) => Value::Float(*f),
                        Constant::String(s) => Value::String(Arc::new(s.clone())),
                        Constant::Function(_) => Value::Null,
                    };
                    self.stack.push(value);
                }
                
                OpCode::LoadTrue => {
                    self.stack.push(Value::Boolean(true));
                }
                
                OpCode::LoadFalse => {
                    self.stack.push(Value::Boolean(false));
                }
                
                OpCode::LoadNull => {
                    self.stack.push(Value::Null);
                }
                
                OpCode::LoadInt => {
                    let value = instruction.operand.unwrap_or(0) as i64;
                    self.stack.push(Value::Integer(value));
                }
                
                OpCode::LoadFloat => {
                    let bits = instruction.operand.unwrap_or(0) as u32;
                    let value = f32::from_bits(bits) as f64;
                    self.stack.push(Value::Float(value));
                }
                
                OpCode::LoadString => {
                    let index = instruction.operand.unwrap_or(0) as usize;
                    let bytecode = self.bytecode.as_ref().unwrap();
                    if let Some(Constant::String(s)) = bytecode.constants.get(index) {
                        self.stack.push(Value::String(Arc::new(s.clone())));
                    } else {
                        self.stack.push(Value::Null);
                    }
                }
                
                OpCode::NewArray => {
                    let size = instruction.operand.unwrap_or(0) as usize;
                    self.stack.push(Value::Array(Vec::with_capacity(size)));
                }
                
                OpCode::ArrayPush => {
                    let value = self.pop()?;
                    if let Value::Array(ref mut arr) = self.stack.last_mut().ok_or(VMError::StackUnderflow)? {
                        arr.push(value);
                    } else {
                        return Err(VMError::InvalidOperation("Expected array for push".to_string()));
                    }
                }
                
                OpCode::ArrayGet => {
                    let index = self.pop()?;
                    let array = self.pop()?;
                    
                    let result = match (&array, &index) {
                        (Value::Array(arr), Value::Integer(idx)) => {
                            if *idx < 0 || *idx as usize >= arr.len() {
                                return Err(VMError::IndexOutOfBounds(*idx as usize));
                            }
                            arr[*idx as usize].clone()
                        }
                        (Value::Dict(dict), Value::String(key)) => {
                            dict.get(key.as_ref()).cloned().unwrap_or(Value::Null)
                        }
                        _ => {
                            return Err(VMError::InvalidOperation(
                                "Invalid index operation".to_string()
                            ))
                        }
                    };
                    self.stack.push(result);
                }
                
                OpCode::ArraySet => {
                    let value = self.pop()?;
                    let index = self.pop()?;
                    let array = self.pop()?;
                    
                    match (array, &index) {
                        (Value::Array(mut arr), Value::Integer(idx)) => {
                            if *idx < 0 || *idx as usize >= arr.len() {
                                return Err(VMError::IndexOutOfBounds(*idx as usize));
                            }
                            arr[*idx as usize] = value;
                            self.stack.push(Value::Array(arr));
                        }
                        _ => {
                            return Err(VMError::InvalidOperation(
                                "Invalid index assignment".to_string()
                            ))
                        }
                    }
                }

                OpCode::Add => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Self::binary_arithmetic(&left, &right, |a, b| a + b, |a, b| a + b)?);
                }

                OpCode::Subtract => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Self::binary_arithmetic(&left, &right, |a, b| a - b, |a, b| a - b)?);
                }

                OpCode::Multiply => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Self::binary_arithmetic(&left, &right, |a, b| a * b, |a, b| a * b)?);
                }

                OpCode::Divide => {
                    let right = self.pop()?;
                    let left = self.pop()?;

                    // Check for division by zero
                    match &right {
                        Value::Integer(0) | Value::Float(0.0) => {
                            return Err(VMError::DivisionByZero);
                        }
                        _ => {}
                    }

                    self.stack.push(Self::binary_arithmetic(&left, &right, |a, b| a / b, |a, b| a / b)?);
                }
                
                OpCode::Modulo => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    
                    match (&left, &right) {
                        (Value::Integer(a), Value::Integer(b)) => {
                            if *b == 0 {
                                return Err(VMError::DivisionByZero);
                            }
                            self.stack.push(Value::Integer(a % b));
                        }
                        _ => {
                            return Err(VMError::InvalidOperation(
                                "Modulo requires integers".to_string()
                            ))
                        }
                    }
                }
                
                OpCode::Power => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    
                    match (&left, &right) {
                        (Value::Integer(a), Value::Integer(b)) => {
                            self.stack.push(Value::Integer(a.pow(*b as u32)));
                        }
                        (Value::Float(a), Value::Float(b)) => {
                            self.stack.push(Value::Float(a.powf(*b)));
                        }
                        (Value::Integer(a), Value::Float(b)) => {
                            self.stack.push(Value::Float((*a as f64).powf(*b)));
                        }
                        (Value::Float(a), Value::Integer(b)) => {
                            self.stack.push(Value::Float(a.powf(*b as f64)));
                        }
                        _ => {
                            return Err(VMError::InvalidOperation(
                                "Power operation type mismatch".to_string()
                            ))
                        }
                    }
                }
                
                OpCode::Negate => {
                    let value = self.pop()?;
                    match value {
                        Value::Integer(i) => self.stack.push(Value::Integer(-i)),
                        Value::Float(f) => self.stack.push(Value::Float(-f)),
                        _ => {
                            return Err(VMError::InvalidOperation(
                                "Negation requires number".to_string()
                            ))
                        }
                    }
                }
                
                OpCode::Concat => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    
                    let result = format!("{}{}", left, right);
                    self.stack.push(Value::String(Arc::new(result)));
                }
                
                OpCode::Inc => {
                    let value = self.pop()?;
                    match value {
                        Value::Integer(i) => self.stack.push(Value::Integer(i + 1)),
                        Value::Float(f) => self.stack.push(Value::Float(f + 1.0)),
                        _ => {
                            return Err(VMError::InvalidOperation(
                                "Increment requires number".to_string()
                            ))
                        }
                    }
                }
                
                OpCode::Dec => {
                    let value = self.pop()?;
                    match value {
                        Value::Integer(i) => self.stack.push(Value::Integer(i - 1)),
                        Value::Float(f) => self.stack.push(Value::Float(f - 1.0)),
                        _ => {
                            return Err(VMError::InvalidOperation(
                                "Decrement requires number".to_string()
                            ))
                        }
                    }
                }
                
                OpCode::Equal => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Value::Boolean(left == right));
                }
                
                OpCode::NotEqual => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Value::Boolean(left != right));
                }
                
                OpCode::Identical => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Value::Boolean(left == right));
                }
                
                OpCode::NotIdentical => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Value::Boolean(left != right));
                }

                OpCode::Less => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Self::compare_values(&left, &right, |a, b| a < b, |a, b| a < b)?);
                }

                OpCode::Greater => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Self::compare_values(&left, &right, |a, b| a > b, |a, b| a > b)?);
                }

                OpCode::LessEqual => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Self::compare_values(&left, &right, |a, b| a <= b, |a, b| a <= b)?);
                }

                OpCode::GreaterEqual => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Self::compare_values(&left, &right, |a, b| a >= b, |a, b| a >= b)?);
                }
                
                OpCode::Not => {
                    let value = self.pop()?;
                    self.stack.push(Value::Boolean(!value.is_truthy()));
                }
                
                OpCode::And => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Value::Boolean(left.is_truthy() && right.is_truthy()));
                }
                
                OpCode::Or => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    self.stack.push(Value::Boolean(left.is_truthy() || right.is_truthy()));
                }
                
                OpCode::Jump => {
                    let offset = instruction.operand.unwrap_or(0) as usize;
                    self.frames.last_mut().unwrap().ip = offset;
                }
                
                OpCode::JumpIfFalse => {
                    let target = instruction.operand.unwrap_or(0) as usize;
                    let value = self.pop()?;
                    if !value.is_truthy() {
                        self.frames.last_mut().unwrap().ip = target;
                    }
                }
                
                OpCode::JumpIfTrue => {
                    let target = instruction.operand.unwrap_or(0) as usize;
                    let value = self.pop()?;
                    if value.is_truthy() {
                        self.frames.last_mut().unwrap().ip = target;
                    }
                }
                
                OpCode::Loop => {
                    let target = instruction.operand.unwrap_or(0) as usize;
                    self.frames.last_mut().unwrap().ip = target;
                }
                
                OpCode::Call => {
                    let arg_count = instruction.operand.unwrap_or(0) as usize;
                    self.call_value(arg_count)?;
                }
                
                OpCode::CallMethod => {
                    let arg_count = instruction.operand.unwrap_or(0) as usize;
                    self.call_value(arg_count)?;
                }
                
                OpCode::Return => {
                    let value = self.pop()?;
                    self.frames.pop();
                    
                    if self.frames.is_empty() {
                        return Ok(Some(value));
                    }
                    
                    let frame = self.frames.last().unwrap();
                    self.stack[frame.slot] = value;
                }
                
                OpCode::ReturnVoid => {
                    self.frames.pop();
                    
                    if self.frames.is_empty() {
                        return Ok(None);
                    }
                }
                
                OpCode::Nop => {
                    // Do nothing
                }
                
                _ => {
                    return Err(VMError::InvalidOperation(format!(
                        "Unknown opcode: {:?}",
                        instruction.opcode
                    )));
                }
            }
            
            // Advance instruction pointer
            self.frames.last_mut().unwrap().ip += 1;
            
            // Check if we've reached the end of bytecode
            if self.frames.last().map_or(true, |f| f.ip >= self.bytecode.as_ref().unwrap().instructions.len()) {
                self.frames.pop();
                if self.frames.is_empty() {
                    return Ok(None);
                }
            }
        }
    }
    
    /// Fetch the current instruction
    fn fetch(&self) -> Instruction {
        let frame = self.frames.last().unwrap();
        let bytecode = self.bytecode.as_ref().unwrap();
        bytecode.instructions[frame.ip].clone()
    }
    
    /// Pop a value from the stack
    fn pop(&mut self) -> VMResult<Value> {
        self.stack.pop().ok_or(VMError::StackUnderflow)
    }
    
    /// Peek at a value on the stack
    fn peek(&self, distance: usize) -> VMResult<&Value> {
        let idx = self.stack.len().checked_sub(distance + 1).ok_or(VMError::StackUnderflow)?;
        self.stack.get(idx).ok_or(VMError::StackUnderflow)
    }

    /// Binary arithmetic helper (handles int and float separately)
    fn binary_arithmetic<FI, FF>(left: &Value, right: &Value, op_int: FI, op_float: FF) -> VMResult<Value>
    where
        FI: Fn(i64, i64) -> i64,
        FF: Fn(f64, f64) -> f64,
    {
        match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(op_int(*a, *b))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(op_float(*a, *b))),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(op_float(*a as f64, *b))),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(op_float(*a, *b as f64))),
            (Value::String(a), Value::String(b)) => {
                // String concatenation via +
                Ok(Value::String(Arc::new(format!("{}{}", a, b))))
            }
            _ => Err(VMError::InvalidOperation(
                "Binary operation type mismatch".to_string(),
            )),
        }
    }

    /// Comparison helper (handles int and float separately)
    fn compare_values<FI, FF>(left: &Value, right: &Value, op_int: FI, op_float: FF) -> VMResult<Value>
    where
        FI: Fn(i64, i64) -> bool,
        FF: Fn(f64, f64) -> bool,
    {
        match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(op_int(*a, *b))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Boolean(op_float(*a, *b))),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Boolean(op_float(*a as f64, *b))),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Boolean(op_float(*a, *b as f64))),
            (Value::String(a), Value::String(b)) => Ok(Value::Boolean(a.as_ref() < b.as_ref())),
            _ => Err(VMError::InvalidOperation(
                "Comparison type mismatch".to_string(),
            )),
        }
    }
    
    /// Call a value (function or callable)
    fn call_value(&mut self, arg_count: usize) -> VMResult<()> {
        let callee = self.stack[self.stack.len() - 1 - arg_count].clone();
        
        match callee {
            Value::Function(func) => {
                // Check arity
                if arg_count != func.arity {
                    return Err(VMError::InvalidOperation(format!(
                        "Expected {} arguments but got {}",
                        func.arity, arg_count
                    )));
                }
                
                // Create new call frame
                let frame = CallFrame::new(func.clone(), self.stack.len() - 1 - arg_count);
                self.frames.push(frame);
                
                // Arguments are already on the stack
                Ok(())
            }
            _ => Err(VMError::NotCallable("Value is not callable".to_string())),
        }
    }
}

impl Default for VirtualMachine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phoenix_compiler::bytecode::{Bytecode, Instruction};
    
    #[test]
    fn test_vm_push_pop() {
        let mut bytecode = Bytecode::new();
        bytecode.add_instruction(Instruction::with_operand(OpCode::LoadInt, 42));
        bytecode.add_instruction(Instruction::new(OpCode::Return));
        
        let mut vm = VirtualMachine::new();
        let result = vm.run(bytecode).unwrap();
        
        assert_eq!(result, Some(Value::Integer(42)));
    }
    
    #[test]
    fn test_vm_arithmetic() {
        let mut bytecode = Bytecode::new();
        bytecode.add_instruction(Instruction::with_operand(OpCode::LoadInt, 10));
        bytecode.add_instruction(Instruction::with_operand(OpCode::LoadInt, 20));
        bytecode.add_instruction(Instruction::new(OpCode::Add));
        bytecode.add_instruction(Instruction::new(OpCode::Return));
        
        let mut vm = VirtualMachine::new();
        let result = vm.run(bytecode).unwrap();
        
        assert_eq!(result, Some(Value::Integer(30)));
    }
}
