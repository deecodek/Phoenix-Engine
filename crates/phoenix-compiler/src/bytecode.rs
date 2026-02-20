//! Bytecode instruction definitions for Phoenix Engine

use serde::{Deserialize, Serialize};

/// A single bytecode instruction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instruction {
    pub opcode: OpCode,
    pub operand: Option<i32>,
}

impl Instruction {
    pub fn new(opcode: OpCode) -> Self {
        Self { opcode, operand: None }
    }
    
    pub fn with_operand(opcode: OpCode, operand: i32) -> Self {
        Self {
            opcode,
            operand: Some(operand),
        }
    }
}

/// Operation codes for the Phoenix VM
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum OpCode {
    // Stack operations
    Push = 0x01,
    Pop = 0x02,
    Dup = 0x03,
    Swap = 0x04,
    
    // Load operations
    LoadLocal = 0x10,
    StoreLocal = 0x11,
    LoadGlobal = 0x12,
    StoreGlobal = 0x13,
    LoadUpvalue = 0x14,
    StoreUpvalue = 0x15,
    
    // Constant operations
    LoadConst = 0x20,
    
    // Literal operations
    LoadTrue = 0x21,
    LoadFalse = 0x22,
    LoadNull = 0x23,
    LoadInt = 0x24,
    LoadFloat = 0x25,
    LoadString = 0x26,
    
    // Array operations
    NewArray = 0x30,
    NewDict = 0x31,
    ArrayPush = 0x32,
    ArrayGet = 0x33,
    ArraySet = 0x34,
    
    // Property operations
    GetProperty = 0x35,
    SetProperty = 0x36,
    GetStatic = 0x37,
    SetStatic = 0x38,
    
    // Arithmetic operations
    Add = 0x40,
    Subtract = 0x41,
    Multiply = 0x42,
    Divide = 0x43,
    Modulo = 0x44,
    Power = 0x45,
    Negate = 0x46,
    Concat = 0x47,
    
    // Increment/Decrement
    Inc = 0x48,
    Dec = 0x49,
    
    // Comparison operations
    Equal = 0x50,
    NotEqual = 0x51,
    Identical = 0x52,
    NotIdentical = 0x53,
    Less = 0x54,
    Greater = 0x55,
    LessEqual = 0x56,
    GreaterEqual = 0x57,
    Spaceship = 0x58,
    
    // Logical operations
    Not = 0x60,
    And = 0x61,
    Or = 0x62,
    Xor = 0x63,
    BitwiseNot = 0x64,
    BitwiseAnd = 0x65,
    BitwiseOr = 0x66,
    BitwiseXor = 0x67,
    ShiftLeft = 0x68,
    ShiftRight = 0x69,
    
    // Jump operations
    Jump = 0x70,
    JumpIfFalse = 0x71,
    JumpIfTrue = 0x72,
    JumpIfNull = 0x73,
    JumpIfNotNull = 0x74,
    Loop = 0x75,
    
    // Call operations
    Call = 0x80,
    CallMethod = 0x81,
    CallStatic = 0x82,
    Return = 0x83,
    ReturnVoid = 0x84,
    
    // Closure operations
    Closure = 0x90,
    CloseUpvalue = 0x91,
    
    // Class operations
    NewInstance = 0xA0,
    GetClass = 0xA1,
    SetClass = 0xA2,
    InstanceOf = 0xA3,
    
    // Exception operations
    Throw = 0xB0,
    TryBegin = 0xB1,
    TryEnd = 0xB2,
    Catch = 0xB3,
    
    // Async operations
    Await = 0xC0,
    AsyncSpawn = 0xC1,
    Yield = 0xC2,
    
    // Debug operations
    DebugLine = 0xF0,
    DebugFunc = 0xF1,
    
    // Special
    Nop = 0xFF,
}

impl OpCode {
    pub fn name(&self) -> &'static str {
        match self {
            OpCode::Push => "PUSH",
            OpCode::Pop => "POP",
            OpCode::Dup => "DUP",
            OpCode::Swap => "SWAP",
            
            OpCode::LoadLocal => "LOAD_LOCAL",
            OpCode::StoreLocal => "STORE_LOCAL",
            OpCode::LoadGlobal => "LOAD_GLOBAL",
            OpCode::StoreGlobal => "STORE_GLOBAL",
            OpCode::LoadUpvalue => "LOAD_UPVALUE",
            OpCode::StoreUpvalue => "STORE_UPVALUE",
            
            OpCode::LoadConst => "LOAD_CONST",
            
            OpCode::LoadTrue => "LOAD_TRUE",
            OpCode::LoadFalse => "LOAD_FALSE",
            OpCode::LoadNull => "LOAD_NULL",
            OpCode::LoadInt => "LOAD_INT",
            OpCode::LoadFloat => "LOAD_FLOAT",
            OpCode::LoadString => "LOAD_STRING",
            
            OpCode::NewArray => "NEW_ARRAY",
            OpCode::NewDict => "NEW_DICT",
            OpCode::ArrayPush => "ARRAY_PUSH",
            OpCode::ArrayGet => "ARRAY_GET",
            OpCode::ArraySet => "ARRAY_SET",
            
            OpCode::GetProperty => "GET_PROPERTY",
            OpCode::SetProperty => "SET_PROPERTY",
            OpCode::GetStatic => "GET_STATIC",
            OpCode::SetStatic => "SET_STATIC",
            
            OpCode::Add => "ADD",
            OpCode::Subtract => "SUB",
            OpCode::Multiply => "MUL",
            OpCode::Divide => "DIV",
            OpCode::Modulo => "MOD",
            OpCode::Power => "POW",
            OpCode::Negate => "NEG",
            OpCode::Concat => "CONCAT",
            
            OpCode::Inc => "INC",
            OpCode::Dec => "DEC",
            
            OpCode::Equal => "EQ",
            OpCode::NotEqual => "NEQ",
            OpCode::Identical => "IDENT",
            OpCode::NotIdentical => "NIDENT",
            OpCode::Less => "LT",
            OpCode::Greater => "GT",
            OpCode::LessEqual => "LTE",
            OpCode::GreaterEqual => "GTE",
            OpCode::Spaceship => "SPACE",
            
            OpCode::Not => "NOT",
            OpCode::And => "AND",
            OpCode::Or => "OR",
            OpCode::Xor => "XOR",
            OpCode::BitwiseNot => "BNOT",
            OpCode::BitwiseAnd => "BAND",
            OpCode::BitwiseOr => "BOR",
            OpCode::BitwiseXor => "BXOR",
            OpCode::ShiftLeft => "SHL",
            OpCode::ShiftRight => "SHR",
            
            OpCode::Jump => "JMP",
            OpCode::JumpIfFalse => "JMPF",
            OpCode::JumpIfTrue => "JMPT",
            OpCode::JumpIfNull => "JMPN",
            OpCode::JumpIfNotNull => "JMPNN",
            OpCode::Loop => "LOOP",
            
            OpCode::Call => "CALL",
            OpCode::CallMethod => "CALL_METHOD",
            OpCode::CallStatic => "CALL_STATIC",
            OpCode::Return => "RET",
            OpCode::ReturnVoid => "RET_VOID",
            
            OpCode::Closure => "CLOSURE",
            OpCode::CloseUpvalue => "CLOSE_UPVALUE",
            
            OpCode::NewInstance => "NEW_INSTANCE",
            OpCode::GetClass => "GET_CLASS",
            OpCode::SetClass => "SET_CLASS",
            OpCode::InstanceOf => "INSTANCEOF",
            
            OpCode::Throw => "THROW",
            OpCode::TryBegin => "TRY_BEGIN",
            OpCode::TryEnd => "TRY_END",
            OpCode::Catch => "CATCH",
            
            OpCode::Await => "AWAIT",
            OpCode::AsyncSpawn => "ASYNC_SPAWN",
            OpCode::Yield => "YIELD",
            
            OpCode::DebugLine => "DEBUG_LINE",
            OpCode::DebugFunc => "DEBUG_FUNC",
            
            OpCode::Nop => "NOP",
        }
    }
    
    /// Returns the number of operands this opcode expects
    pub fn operand_count(&self) -> usize {
        match self {
            OpCode::Nop | OpCode::Pop | OpCode::Dup | OpCode::Swap | OpCode::LoadTrue
            | OpCode::LoadFalse | OpCode::LoadNull | OpCode::Add | OpCode::Subtract
            | OpCode::Multiply | OpCode::Divide | OpCode::Modulo | OpCode::Power
            | OpCode::Negate | OpCode::Concat | OpCode::Inc | OpCode::Dec | OpCode::Equal
            | OpCode::NotEqual | OpCode::Identical | OpCode::NotIdentical | OpCode::Less
            | OpCode::Greater | OpCode::LessEqual | OpCode::GreaterEqual | OpCode::Spaceship
            | OpCode::Not | OpCode::And | OpCode::Or | OpCode::Xor | OpCode::BitwiseNot
            | OpCode::BitwiseAnd | OpCode::BitwiseOr | OpCode::BitwiseXor | OpCode::ShiftLeft
            | OpCode::ShiftRight | OpCode::Return | OpCode::ReturnVoid | OpCode::Await
            | OpCode::Yield | OpCode::ArrayPush | OpCode::ArrayGet | OpCode::ArraySet
            | OpCode::GetProperty | OpCode::SetProperty | OpCode::GetStatic | OpCode::SetStatic
            | OpCode::InstanceOf | OpCode::Throw | OpCode::CloseUpvalue => 0,
            
            OpCode::Push | OpCode::LoadLocal | OpCode::StoreLocal | OpCode::LoadGlobal
            | OpCode::StoreGlobal | OpCode::LoadUpvalue | OpCode::StoreUpvalue
            | OpCode::LoadConst | OpCode::LoadInt | OpCode::LoadFloat | OpCode::LoadString
            | OpCode::NewArray | OpCode::NewDict | OpCode::Jump | OpCode::JumpIfFalse
            | OpCode::JumpIfTrue | OpCode::JumpIfNull | OpCode::JumpIfNotNull | OpCode::Loop
            | OpCode::Call | OpCode::CallMethod | OpCode::CallStatic | OpCode::Closure
            | OpCode::NewInstance | OpCode::GetClass | OpCode::SetClass | OpCode::AsyncSpawn
            | OpCode::DebugLine | OpCode::DebugFunc | OpCode::TryBegin | OpCode::TryEnd
            | OpCode::Catch => 1,
        }
    }
}

/// A compiled bytecode chunk
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bytecode {
    pub instructions: Vec<Instruction>,
    pub constants: Vec<Constant>,
    pub debug_info: DebugInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Constant {
    Integer(i64),
    Float(f64),
    String(String),
    Function(String),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DebugInfo {
    pub source_lines: Vec<LineInfo>,
    pub function_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineInfo {
    pub offset: usize,
    pub line: usize,
}

impl Bytecode {
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
            constants: Vec::new(),
            debug_info: DebugInfo::default(),
        }
    }
    
    pub fn add_instruction(&mut self, instruction: Instruction) -> usize {
        let offset = self.instructions.len();
        self.instructions.push(instruction);
        offset
    }
    
    pub fn add_constant(&mut self, constant: Constant) -> usize {
        let index = self.constants.len();
        self.constants.push(constant);
        index
    }
    
    pub fn patch_jump(&mut self, offset: usize, target: usize) {
        if let Some(instruction) = self.instructions.get_mut(offset) {
            instruction.operand = Some(target as i32);
        }
    }
    
    pub fn disassemble(&self, name: &str) -> String {
        let mut output = String::new();
        output.push_str(&format!("== {} ==\n", name));
        
        let mut offset = 0;
        while offset < self.instructions.len() {
            offset = self.disassemble_instruction(offset, &mut output);
        }
        
        output
    }
    
    fn disassemble_instruction(&self, offset: usize, output: &mut String) -> usize {
        let instruction = &self.instructions[offset];
        
        output.push_str(&format!("{:04} ", offset));
        
        // Add line number info if available
        if let Some(line_info) = self.debug_info.source_lines.iter().find(|l| l.offset == offset) {
            output.push_str(&format!("[{:04}] ", line_info.line));
        } else {
            output.push_str("     ");
        }
        
        output.push_str(&format!("{:14}", instruction.opcode.name()));
        
        if let Some(operand) = instruction.operand {
            match instruction.opcode {
                OpCode::LoadConst => {
                    if let Some(constant) = self.constants.get(operand as usize) {
                        output.push_str(&format!(" '{}'", match constant {
                            Constant::Integer(i) => format!("{}", i),
                            Constant::Float(f) => format!("{}", f),
                            Constant::String(s) => format!("\"{}\"", s),
                            Constant::Function(f) => format!("fn@{}", f),
                        }));
                    }
                }
                OpCode::Jump | OpCode::JumpIfFalse | OpCode::JumpIfTrue | OpCode::JumpIfNull
                | OpCode::JumpIfNotNull | OpCode::Loop => {
                    output.push_str(&format!(" -> {}", offset + 1 + operand as usize));
                }
                _ => {
                    output.push_str(&format!(" {}", operand));
                }
            }
        }
        
        output.push('\n');
        
        offset + 1
    }
}

impl Default for Bytecode {
    fn default() -> Self {
        Self::new()
    }
}
