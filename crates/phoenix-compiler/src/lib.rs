//! Phoenix Compiler - AST to bytecode compilation

pub mod bytecode;
pub mod compiler;

pub use bytecode::{Bytecode, Instruction, OpCode};
pub use compiler::Compiler;
