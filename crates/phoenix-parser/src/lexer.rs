//! Lexer (Scanner) for Phoenix language
//!
//! Converts source code into a stream of tokens

use crate::error::LexerError;

type Result<T> = std::result::Result<T, LexerError>;

/// Position in source code
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl Position {
    pub fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }
    
    pub fn advance(&mut self, ch: char) {
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
    }
}

/// Token kinds for Phoenix language
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Function,
    Async,
    Await,
    Let,
    If,
    Else,
    ElseIf,
    While,
    For,
    Foreach,
    In,
    Return,
    Class,
    Interface,
    Trait,
    Extends,
    Implements,
    Use,
    As,
    New,
    Echo,
    Print,
    True,
    False,
    Match,
    Case,
    Default,
    Break,
    Continue,
    Throw,
    Try,
    Catch,
    Finally,
    Namespace,
    UseTrait,
    Static,
    Public,
    Private,
    Protected,
    Final,
    Abstract,
    Const,
    
    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Pow,
    EqEq,
    EqEqEq,
    Neq,
    NeqEq,
    Lt,
    Gt,
    Le,
    Ge,
    Spaceship,
    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    PowEq,
    Concat,
    ConcatEq,
    And,
    Or,
    Xor,
    AndEq,
    OrEq,
    XorEq,
    Not,
    Tilde,
    Question,
    QuestionQuestion,
    Colon,
    DoubleArrow,
    
    // Increment/Decrement
    Inc,
    Dec,
    
    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Semi,
    Comma,
    Dot,
    Arrow,
    DoubleColon,
    
    // Literals
    Identifier(String),
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Null,
    
    // Special
    Eof,
    Whitespace,
    Comment(String),
    DocComment(String),
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::Function => write!(f, "function"),
            TokenKind::Async => write!(f, "async"),
            TokenKind::Await => write!(f, "await"),
            TokenKind::Let => write!(f, "let"),
            TokenKind::If => write!(f, "if"),
            TokenKind::Else => write!(f, "else"),
            TokenKind::ElseIf => write!(f, "elseif"),
            TokenKind::While => write!(f, "while"),
            TokenKind::For => write!(f, "for"),
            TokenKind::Foreach => write!(f, "foreach"),
            TokenKind::In => write!(f, "in"),
            TokenKind::Return => write!(f, "return"),
            TokenKind::Class => write!(f, "class"),
            TokenKind::Interface => write!(f, "interface"),
            TokenKind::Trait => write!(f, "trait"),
            TokenKind::Extends => write!(f, "extends"),
            TokenKind::Implements => write!(f, "implements"),
            TokenKind::Use => write!(f, "use"),
            TokenKind::As => write!(f, "as"),
            TokenKind::UseTrait => write!(f, "use trait"),
            TokenKind::New => write!(f, "new"),
            TokenKind::Echo => write!(f, "echo"),
            TokenKind::Print => write!(f, "print"),
            TokenKind::Match => write!(f, "match"),
            TokenKind::Case => write!(f, "case"),
            TokenKind::Default => write!(f, "default"),
            TokenKind::Break => write!(f, "break"),
            TokenKind::Continue => write!(f, "continue"),
            TokenKind::Throw => write!(f, "throw"),
            TokenKind::Try => write!(f, "try"),
            TokenKind::Catch => write!(f, "catch"),
            TokenKind::Finally => write!(f, "finally"),
            TokenKind::Namespace => write!(f, "namespace"),
            TokenKind::Static => write!(f, "static"),
            TokenKind::Public => write!(f, "public"),
            TokenKind::Private => write!(f, "private"),
            TokenKind::Protected => write!(f, "protected"),
            TokenKind::Final => write!(f, "final"),
            TokenKind::Abstract => write!(f, "abstract"),
            TokenKind::Const => write!(f, "const"),

            TokenKind::Plus => write!(f, "+"),
            TokenKind::Minus => write!(f, "-"),
            TokenKind::Star => write!(f, "*"),
            TokenKind::Slash => write!(f, "/"),
            TokenKind::Percent => write!(f, "%"),
            TokenKind::Pow => write!(f, "**"),
            TokenKind::EqEq => write!(f, "=="),
            TokenKind::EqEqEq => write!(f, "==="),
            TokenKind::Neq => write!(f, "!="),
            TokenKind::NeqEq => write!(f, "<>"),
            TokenKind::Lt => write!(f, "<"),
            TokenKind::Gt => write!(f, ">"),
            TokenKind::Le => write!(f, "<="),
            TokenKind::Ge => write!(f, ">="),
            TokenKind::Spaceship => write!(f, "<=>"),
            TokenKind::Eq => write!(f, "="),
            TokenKind::PlusEq => write!(f, "+="),
            TokenKind::MinusEq => write!(f, "-="),
            TokenKind::StarEq => write!(f, "*="),
            TokenKind::SlashEq => write!(f, "/="),
            TokenKind::PercentEq => write!(f, "%="),
            TokenKind::PowEq => write!(f, "**="),
            TokenKind::Concat => write!(f, "."),
            TokenKind::ConcatEq => write!(f, ".="),
            TokenKind::And => write!(f, "&&"),
            TokenKind::Or => write!(f, "||"),
            TokenKind::Xor => write!(f, "xor"),
            TokenKind::AndEq => write!(f, "&&="),
            TokenKind::OrEq => write!(f, "||="),
            TokenKind::XorEq => write!(f, "xor="),
            TokenKind::Not => write!(f, "!"),
            TokenKind::Tilde => write!(f, "~"),
            TokenKind::Question => write!(f, "?"),
            TokenKind::QuestionQuestion => write!(f, "??"),
            TokenKind::Colon => write!(f, ":"),
            TokenKind::DoubleArrow => write!(f, "=>"),

            TokenKind::Inc => write!(f, "++"),
            TokenKind::Dec => write!(f, "--"),

            TokenKind::LParen => write!(f, "("),
            TokenKind::RParen => write!(f, ")"),
            TokenKind::LBrace => write!(f, "{{"),
            TokenKind::RBrace => write!(f, "}}"),
            TokenKind::LBracket => write!(f, "["),
            TokenKind::RBracket => write!(f, "]"),
            TokenKind::Semi => write!(f, ";"),
            TokenKind::Comma => write!(f, ","),
            TokenKind::Dot => write!(f, "."),
            TokenKind::Arrow => write!(f, "->"),
            TokenKind::DoubleColon => write!(f, "::"),

            TokenKind::Identifier(_) => write!(f, "identifier"),
            TokenKind::Integer(_) => write!(f, "integer"),
            TokenKind::Float(_) => write!(f, "float"),
            TokenKind::String(_) => write!(f, "string"),
            TokenKind::Boolean(_) => write!(f, "boolean"),
            TokenKind::Null => write!(f, "null"),
            TokenKind::True => write!(f, "true"),
            TokenKind::False => write!(f, "false"),

            TokenKind::Eof => write!(f, "end of file"),
            TokenKind::Whitespace => write!(f, "whitespace"),
            TokenKind::Comment(_) => write!(f, "comment"),
            TokenKind::DocComment(_) => write!(f, "doc comment"),
        }
    }
}

/// A single token from the source
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub position: Position,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: String, position: Position) -> Self {
        Self { kind, lexeme, position }
    }
    
    pub fn line(&self) -> usize {
        self.position.line
    }
    
    pub fn column(&self) -> usize {
        self.position.column
    }
}

/// Lexer for Phoenix language
pub struct Lexer {
    source: Vec<char>,
    pos: Position,
    current: usize,
    start: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            pos: Position::new(1, 1),
            current: 0,
            start: 0,
        }
    }
    
    fn peek(&self) -> Option<char> {
        self.source.get(self.current).copied()
    }
    
    fn peek_next(&self) -> Option<char> {
        self.source.get(self.current + 1).copied()
    }
    
    fn advance(&mut self) -> Option<char> {
        let ch = self.peek();
        if let Some(ch) = ch {
            self.pos.advance(ch);
            self.current += 1;
        }
        ch
    }
    
    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }
    
    fn slice(&self) -> String {
        self.source[self.start..self.current].iter().collect()
    }
    
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }
    
    fn skip_comment(&mut self) -> Result<()> {
        let start_pos = self.pos;
        
        if self.match_char('/') {
            if self.match_char('/') {
                // Line comment
                while let Some(ch) = self.peek() {
                    if ch == '\n' {
                        break;
                    }
                    self.advance();
                }
            } else if self.match_char('*') {
                // Block comment
                let mut nested = 0;
                loop {
                    match self.peek() {
                        None => {
                            return Err(LexerError::UnterminatedComment(
                                start_pos.line,
                                start_pos.column,
                            ))
                        }
                        Some('*') => {
                            self.advance();
                            if self.match_char('/') {
                                if nested == 0 {
                                    break;
                                }
                                nested -= 1;
                            }
                        }
                        Some('/') => {
                            self.advance();
                            if self.match_char('*') {
                                nested += 1;
                            }
                        }
                        Some(_) => {
                            self.advance();
                        }
                    }
                }
            }
        }
        Ok(())
    }
    
    fn read_string(&mut self, quote: char) -> Result<TokenKind> {
        let start_pos = self.pos;
        // Opening quote already skipped by caller

        let mut value = String::new();
        loop {
            match self.peek() {
                None => {
                    return Err(LexerError::UnterminatedString(
                        start_pos.line,
                        start_pos.column,
                    ))
                }
                Some(ch) if ch == quote => {
                    self.advance();
                    break;
                }
                Some('\\') => {
                    self.advance();
                    match self.peek() {
                        Some('n') => {
                            self.advance();
                            value.push('\n');
                        }
                        Some('r') => {
                            self.advance();
                            value.push('\r');
                        }
                        Some('t') => {
                            self.advance();
                            value.push('\t');
                        }
                        Some('\\') => {
                            self.advance();
                            value.push('\\');
                        }
                        Some('"') => {
                            self.advance();
                            value.push('"');
                        }
                        Some('\'') => {
                            self.advance();
                            value.push('\'');
                        }
                        Some('$') => {
                            self.advance();
                            value.push('$');
                        }
                        Some(ch) => {
                            value.push(ch);
                            self.advance();
                        }
                        None => break,
                    }
                }
                Some(ch) => {
                    value.push(ch);
                    self.advance();
                }
            }
        }
        
        Ok(TokenKind::String(value))
    }
    
    fn read_number(&mut self) -> Result<TokenKind> {
        let start_pos = self.pos;
        let mut is_float = false;
        
        // Read integer part
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                self.advance();
            } else {
                break;
            }
        }
        
        // Check for float
        if self.peek() == Some('.') && self.peek_next().map_or(false, |c| c.is_ascii_digit()) {
            is_float = true;
            self.advance(); // Skip '.'
            while let Some(ch) = self.peek() {
                if ch.is_ascii_digit() {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        
        // Check for exponent
        if matches!(self.peek(), Some('e') | Some('E')) {
            is_float = true;
            self.advance();
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.advance();
            }
            while let Some(ch) = self.peek() {
                if ch.is_ascii_digit() {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        let lexeme = self.slice();

        if is_float {
            match lexeme.parse::<f64>() {
                Ok(value) => Ok(TokenKind::Float(value)),
                Err(_) => Err(LexerError::InvalidNumberLiteral(
                    start_pos.line,
                    start_pos.column,
                )),
            }
        } else {
            match lexeme.parse::<i64>() {
                Ok(value) => Ok(TokenKind::Integer(value)),
                Err(_) => Err(LexerError::InvalidNumberLiteral(
                    start_pos.line,
                    start_pos.column,
                )),
            }
        }
    }
    
    fn read_identifier(&mut self) -> TokenKind {
        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || ch == '_' || ch == '$' {
                self.advance();
            } else {
                break;
            }
        }
        
        let lexeme = self.slice();
        
        // Check for keywords
        match lexeme.as_str() {
            "function" => TokenKind::Function,
            "async" => TokenKind::Async,
            "await" => TokenKind::Await,
            "let" => TokenKind::Let,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "elseif" => TokenKind::ElseIf,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "foreach" => TokenKind::Foreach,
            "in" => TokenKind::In,
            "return" => TokenKind::Return,
            "class" => TokenKind::Class,
            "interface" => TokenKind::Interface,
            "trait" => TokenKind::Trait,
            "extends" => TokenKind::Extends,
            "implements" => TokenKind::Implements,
            "use" => TokenKind::Use,
            "as" => TokenKind::As,
            "new" => TokenKind::New,
            "echo" => TokenKind::Echo,
            "print" => TokenKind::Print,
            "null" => TokenKind::Null,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "match" => TokenKind::Match,
            "case" => TokenKind::Case,
            "default" => TokenKind::Default,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "throw" => TokenKind::Throw,
            "try" => TokenKind::Try,
            "catch" => TokenKind::Catch,
            "finally" => TokenKind::Finally,
            "namespace" => TokenKind::Namespace,
            "static" => TokenKind::Static,
            "public" => TokenKind::Public,
            "private" => TokenKind::Private,
            "protected" => TokenKind::Protected,
            "final" => TokenKind::Final,
            "abstract" => TokenKind::Abstract,
            "const" => TokenKind::Const,
            _ => TokenKind::Identifier(lexeme),
        }
    }
    
    pub fn next_token(&mut self) -> Result<Token> {
        loop {
            self.start = self.current;
            let start_pos = self.pos;
            
            match self.peek() {
                None => return Ok(Token::new(TokenKind::Eof, String::new(), start_pos)),
                
                Some(ch) if ch.is_whitespace() => {
                    self.skip_whitespace();
                    continue;
                }

                Some('/') => {
                    self.advance();
                    if matches!(self.peek(), Some('/') | Some('*')) {
                        self.skip_comment()?;
                        continue;
                    }
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::SlashEq, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Slash, self.slice(), start_pos));
                }

                Some('"') | Some('\'') => {
                    let quote = self.advance().unwrap();
                    let kind = self.read_string(quote)?;
                    return Ok(Token::new(kind, self.slice(), start_pos));
                }
                
                Some(ch) if ch.is_ascii_digit() => {
                    let kind = self.read_number()?;
                    return Ok(Token::new(kind, self.slice(), start_pos));
                }
                
                Some(ch) if ch.is_alphabetic() || ch == '_' => {
                    let kind = self.read_identifier();
                    return Ok(Token::new(kind, self.slice(), start_pos));
                }
                
                Some('$') => {
                    self.advance();
                    // Variable identifier
                    let var_start = self.current;
                    while let Some(ch) = self.peek() {
                        if ch.is_alphanumeric() || ch == '_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let var_name: String = self.source[var_start..self.current].iter().collect();
                    return Ok(Token::new(
                        TokenKind::Identifier(format!("${}", var_name)),
                        self.slice(),
                        start_pos,
                    ));
                }
                
                Some('<') => {
                    self.advance();
                    // Check for PHP opening tag: <?php or <?=
                    if self.match_char('?') {
                        if self.match_char('p') && self.match_char('h') && self.match_char('p') {
                            // Skip <?php, continue lexing
                            self.skip_whitespace();
                            self.start = self.current;
                            continue;
                        } else {
                            // Short open tag <?=
                            self.skip_whitespace();
                            self.start = self.current;
                            continue;
                        }
                    }
                    // Handle < operator
                    if self.match_char('=') {
                        if self.match_char('>') {
                            return Ok(Token::new(TokenKind::Spaceship, self.slice(), start_pos));
                        }
                        return Ok(Token::new(TokenKind::Le, self.slice(), start_pos));
                    }
                    if self.match_char('<') {
                        // Left shift
                        return Ok(Token::new(TokenKind::Lt, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Lt, self.slice(), start_pos));
                }
                
                Some('+') => {
                    self.advance();
                    if self.match_char('+') {
                        return Ok(Token::new(TokenKind::Inc, self.slice(), start_pos));
                    }
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::PlusEq, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Plus, self.slice(), start_pos));
                }
                
                Some('-') => {
                    self.advance();
                    if self.match_char('-') {
                        return Ok(Token::new(TokenKind::Dec, self.slice(), start_pos));
                    }
                    if self.match_char('>') {
                        return Ok(Token::new(TokenKind::Arrow, self.slice(), start_pos));
                    }
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::MinusEq, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Minus, self.slice(), start_pos));
                }
                
                Some('*') => {
                    self.advance();
                    if self.match_char('*') {
                        if self.match_char('=') {
                            return Ok(Token::new(TokenKind::PowEq, self.slice(), start_pos));
                        }
                        return Ok(Token::new(TokenKind::Pow, self.slice(), start_pos));
                    }
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::StarEq, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Star, self.slice(), start_pos));
                }

                Some('%') => {
                    self.advance();
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::PercentEq, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Percent, self.slice(), start_pos));
                }
                
                Some('=') => {
                    self.advance();
                    if self.match_char('=') {
                        if self.match_char('=') {
                            return Ok(Token::new(TokenKind::EqEqEq, self.slice(), start_pos));
                        }
                        return Ok(Token::new(TokenKind::EqEq, self.slice(), start_pos));
                    }
                    if self.match_char('>') {
                        return Ok(Token::new(TokenKind::DoubleArrow, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Eq, self.slice(), start_pos));
                }
                
                Some('!') => {
                    self.advance();
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::Neq, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Not, self.slice(), start_pos));
                }

                Some('<') => {
                    self.advance();
                    // Check for PHP opening tag: <?php or <?=
                    if self.match_char('?') {
                        // Skip optional 'php' keyword
                        if self.peek() == Some('p') {
                            self.advance(); // p
                            if self.peek() == Some('h') {
                                self.advance(); // h
                                if self.peek() == Some('p') {
                                    self.advance(); // p
                                }
                            }
                        }
                        // Skip any whitespace after <?php
                        self.skip_whitespace();
                        // Reset start position for next token
                        self.start = self.current;
                        continue;
                    }
                    // Handle < operator
                    if self.match_char('=') {
                        if self.match_char('>') {
                            return Ok(Token::new(TokenKind::Spaceship, self.slice(), start_pos));
                        }
                        return Ok(Token::new(TokenKind::Le, self.slice(), start_pos));
                    }
                    if self.match_char('<') {
                        // Left shift or here-doc (simplified for now)
                        return Ok(Token::new(TokenKind::Lt, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Lt, self.slice(), start_pos));
                }

                Some('>') => {
                    self.advance();
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::Ge, self.slice(), start_pos));
                    }
                    if self.match_char('>') {
                        // Right shift (simplified for now)
                        return Ok(Token::new(TokenKind::Gt, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Gt, self.slice(), start_pos));
                }

                Some('?') => {
                    self.advance();
                    // Check for PHP closing tag: ?>
                    if self.match_char('>') {
                        // Skip PHP closing tag
                        // Reset start position for next token
                        self.start = self.current;
                        continue;
                    }
                    if self.match_char('?') {
                        return Ok(Token::new(TokenKind::QuestionQuestion, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Question, self.slice(), start_pos));
                }
                
                Some('&') => {
                    self.advance();
                    if self.match_char('&') {
                        if self.match_char('=') {
                            return Ok(Token::new(TokenKind::AndEq, self.slice(), start_pos));
                        }
                        return Ok(Token::new(TokenKind::And, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::And, self.slice(), start_pos));
                }
                
                Some('|') => {
                    self.advance();
                    if self.match_char('|') {
                        if self.match_char('=') {
                            return Ok(Token::new(TokenKind::OrEq, self.slice(), start_pos));
                        }
                        return Ok(Token::new(TokenKind::Or, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Or, self.slice(), start_pos));
                }
                
                Some('^') => {
                    self.advance();
                    // XOR operator (simplified)
                    return Ok(Token::new(TokenKind::Xor, self.slice(), start_pos));
                }
                
                Some('~') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::Tilde, self.slice(), start_pos));
                }
                
                Some(':') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::Colon, self.slice(), start_pos));
                }
                
                Some(';') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::Semi, self.slice(), start_pos));
                }
                
                Some(',') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::Comma, self.slice(), start_pos));
                }
                
                Some('.') => {
                    self.advance();
                    if self.match_char('=') {
                        return Ok(Token::new(TokenKind::ConcatEq, self.slice(), start_pos));
                    }
                    return Ok(Token::new(TokenKind::Concat, self.slice(), start_pos));
                }
                
                Some('(') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::LParen, self.slice(), start_pos));
                }
                
                Some(')') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::RParen, self.slice(), start_pos));
                }
                
                Some('{') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::LBrace, self.slice(), start_pos));
                }
                
                Some('}') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::RBrace, self.slice(), start_pos));
                }
                
                Some('[') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::LBracket, self.slice(), start_pos));
                }
                
                Some(']') => {
                    self.advance();
                    return Ok(Token::new(TokenKind::RBracket, self.slice(), start_pos));
                }

                Some(ch) => {
                    self.advance();
                    return Err(LexerError::UnexpectedCharacter(
                        ch,
                        start_pos.line,
                        start_pos.column,
                    ));
                }
            }
        }
    }
    
    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            let is_eof = token.kind == TokenKind::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }
        Ok(tokens)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_simple_tokens() {
        let source = "let x = 42;";
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("x".to_string()));
        assert_eq!(tokens[2].kind, TokenKind::Eq);
        assert_eq!(tokens[3].kind, TokenKind::Integer(42));
        assert_eq!(tokens[4].kind, TokenKind::Semi);
        assert_eq!(tokens[5].kind, TokenKind::Eof);
    }
    
    #[test]
    fn test_string_literal() {
        let source = r#""Hello, World!""#;
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0].kind, TokenKind::String("Hello, World!".to_string()));
    }
    
    #[test]
    fn test_function_declaration() {
        let source = "function add(a: int, b: int): int { return a + b; }";
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0].kind, TokenKind::Function);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("add".to_string()));
    }
}
