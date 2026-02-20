//! Error types for the Phoenix parser

use std::fmt;

/// Position information for errors
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}", self.line, self.column)
    }
}

/// Errors that can occur during lexing
#[derive(Debug, Clone, PartialEq)]
pub enum LexerError {
    UnexpectedCharacter(char, usize, usize),
    UnterminatedString(usize, usize),
    UnterminatedComment(usize, usize),
    InvalidNumberLiteral(usize, usize),
}

impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LexerError::UnexpectedCharacter(ch, line, col) => {
                write!(f, "Unexpected character '{}' at line {}, column {}", ch, line, col)
            }
            LexerError::UnterminatedString(line, col) => {
                write!(f, "Unterminated string literal at line {}, column {}", line, col)
            }
            LexerError::UnterminatedComment(line, col) => {
                write!(f, "Unterminated comment at line {}, column {}", line, col)
            }
            LexerError::InvalidNumberLiteral(line, col) => {
                write!(f, "Invalid number literal at line {}, column {}", line, col)
            }
        }
    }
}

impl std::error::Error for LexerError {}

/// Errors that can occur during parsing
#[derive(Debug, Clone)]
pub enum ParseError {
    UnexpectedToken {
        expected: String,
        found: String,
        line: usize,
        column: usize,
    },
    UnexpectedEof {
        line: usize,
        column: usize,
    },
    SyntaxError {
        message: String,
        line: usize,
        column: usize,
    },
    LexerError(LexerError),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedToken { expected, found, line, column } => {
                write!(f, "Unexpected token: expected {}, found {} at line {}, column {}", 
                       expected, found, line, column)
            }
            ParseError::UnexpectedEof { line, column } => {
                write!(f, "Unexpected end of file at line {}, column {}", line, column)
            }
            ParseError::SyntaxError { message, line, column } => {
                write!(f, "Syntax error: {} at line {}, column {}", message, line, column)
            }
            ParseError::LexerError(err) => {
                write!(f, "Lexing error: {}", err)
            }
        }
    }
}

impl std::error::Error for ParseError {}

impl From<LexerError> for ParseError {
    fn from(err: LexerError) -> Self {
        ParseError::LexerError(err)
    }
}

pub type Result<T> = std::result::Result<T, ParseError>;
