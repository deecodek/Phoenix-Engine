//! Phoenix Parser - Lexer, Parser, and AST definitions
//!
//! This crate handles the transformation of Phoenix source code
//! from raw text into an Abstract Syntax Tree (AST).

pub mod lexer;
pub mod parser;
pub mod ast;
pub mod error;

pub use ast::*;
pub use error::ParseError;
pub use lexer::{Lexer, Token, TokenKind};
pub use parser::Parser;
