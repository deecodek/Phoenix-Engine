//! Parser for Phoenix language
//!
//! Converts a stream of tokens into an Abstract Syntax Tree (AST)

use crate::ast::*;
use crate::error::{ParseError, Result};
use crate::lexer::{Token, TokenKind};

/// Parser for Phoenix language
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }
    
    pub fn parse(mut self) -> Result<Program> {
        let start_pos = self.peek_position();
        let mut statements = Vec::new();
        
        while !self.is_at_end() {
            if let Some(stmt) = self.parse_statement()? {
                statements.push(stmt);
            }
        }
        
        let end_pos = self.previous_position();
        Ok(Program {
            statements,
            span: Span::new(start_pos.0, end_pos.0, start_pos.1, start_pos.2),
        })
    }
    
    fn is_at_end(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Eof)
    }
    
    fn peek(&self) -> &Token {
        self.tokens.get(self.current).unwrap_or_else(|| {
            // Return a synthetic EOF token
            static EOF_TOKEN: Option<Token> = None;
            EOF_TOKEN.as_ref().unwrap()
        })
    }

    fn previous(&self) -> &Token {
        self.tokens.get(self.current - 1).unwrap_or_else(|| self.peek())
    }

    #[allow(dead_code)]
    fn peek_token_info(&self) -> (usize, usize, usize, String) {
        let token = self.peek();
        (token.lexeme.len(), token.line(), token.column(), token.lexeme.clone())
    }

    /// Get previous token info as owned values (avoids borrow issues)
    fn previous_token_info(&self) -> (usize, usize, usize, String) {
        let token = self.previous();
        (token.lexeme.len(), token.line(), token.column(), token.lexeme.clone())
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }
    
    fn peek_position(&self) -> (usize, usize, usize) {
        let token = self.peek();
        (token.lexeme.len(), token.line(), token.column())
    }
    
    fn previous_position(&self) -> (usize, usize) {
        let token = self.previous();
        (token.lexeme.len() + token.column(), token.line())
    }
    
    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(kind)
    }
    
    fn match_token(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }
    
    fn match_any(&mut self, kinds: &[TokenKind]) -> bool {
        for kind in kinds {
            if self.match_token(kind) {
                return true;
            }
        }
        false
    }
    
    fn expect(&mut self, kind: &TokenKind, message: &str) -> Result<Token> {
        if self.check(kind) {
            Ok(self.advance().clone())
        } else {
            let token = self.peek();
            Err(ParseError::SyntaxError {
                message: format!("{}. Expected {}, found {}", message, kind, token.kind),
                line: token.line(),
                column: token.column(),
            })
        }
    }
    
    #[allow(dead_code)]
    fn synchronize(&mut self) {
        self.advance();
        while !self.is_at_end() {
            if self.previous().kind == TokenKind::Semi {
                return;
            }
            match self.peek().kind {
                TokenKind::Function
                | TokenKind::Class
                | TokenKind::Interface
                | TokenKind::Trait
                | TokenKind::If
                | TokenKind::While
                | TokenKind::For
                | TokenKind::Foreach
                | TokenKind::Return
                | TokenKind::Echo
                | TokenKind::Let => return,
                _ => {}
            }
            self.advance();
        }
    }
    
    fn parse_statement(&mut self) -> Result<Option<Statement>> {
        if self.match_token(&TokenKind::Let) {
            return Ok(Some(Statement::Let(self.parse_let_statement()?)));
        }
        
        if self.match_token(&TokenKind::Echo) {
            return Ok(Some(Statement::Echo(self.parse_echo_statement()?)));
        }
        
        if self.match_token(&TokenKind::Return) {
            return Ok(Some(Statement::Return(self.parse_return_statement()?)));
        }
        
        if self.match_token(&TokenKind::If) {
            return Ok(Some(Statement::If(self.parse_if_statement()?)));
        }
        
        if self.match_token(&TokenKind::While) {
            return Ok(Some(Statement::While(self.parse_while_statement()?)));
        }
        
        if self.match_token(&TokenKind::For) {
            if self.check(&TokenKind::In) {
                // This would be handled differently, but for now treat as regular for
            }
            return Ok(Some(Statement::For(self.parse_for_statement()?)));
        }
        
        if self.match_token(&TokenKind::Foreach) {
            return Ok(Some(Statement::ForEach(self.parse_foreach_statement()?)));
        }
        
        if self.match_token(&TokenKind::Function) {
            return Ok(Some(Statement::Function(self.parse_function_declaration()?)));
        }
        
        if self.match_token(&TokenKind::Async) {
            if self.check(&TokenKind::Function) {
                self.advance(); // consume 'function'
                return Ok(Some(Statement::AsyncFunction(
                    self.parse_async_function_declaration()?,
                )));
            }
        }
        
        if self.match_token(&TokenKind::Class) {
            return Ok(Some(Statement::Class(self.parse_class_declaration()?)));
        }
        
        if self.match_token(&TokenKind::Interface) {
            return Ok(Some(Statement::Interface(
                self.parse_interface_declaration()?,
            )));
        }
        
        if self.match_token(&TokenKind::Trait) {
            return Ok(Some(Statement::Trait(self.parse_trait_declaration()?)));
        }
        
        if self.match_token(&TokenKind::Namespace) {
            return Ok(Some(Statement::Namespace(self.parse_namespace_declaration()?)));
        }
        
        if self.match_token(&TokenKind::Use) {
            return Ok(Some(Statement::Use(self.parse_use_statement()?)));
        }
        
        if self.match_token(&TokenKind::Break) {
            return Ok(Some(Statement::Break(self.parse_break_statement()?)));
        }
        
        if self.match_token(&TokenKind::Continue) {
            return Ok(Some(Statement::Continue(self.parse_continue_statement()?)));
        }
        
        if self.match_token(&TokenKind::Throw) {
            return Ok(Some(Statement::Throw(self.parse_throw_statement()?)));
        }
        
        if self.match_token(&TokenKind::Try) {
            return Ok(Some(Statement::Try(self.parse_try_statement()?)));
        }
        
        if self.check(&TokenKind::LBrace) {
            return Ok(Some(Statement::Block(self.parse_block_statement()?)));
        }
        
        // Expression statement or empty statement
        if self.check(&TokenKind::Semi) {
            self.advance();
            return Ok(None);
        }
        
        Ok(Some(Statement::Expression(self.parse_expression_statement()?)))
    }
    
    fn parse_let_statement(&mut self) -> Result<LetStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;

        let type_annotation = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type_hint()?)
        } else {
            None
        };

        self.expect(&TokenKind::Eq, "Expected '=' after variable name")?;

        let value = Some(self.parse_expression()?);
        self.expect(&TokenKind::Semi, "Expected ';' after let statement")?;

        Ok(LetStatement {
            name,
            type_annotation,
            value,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_echo_statement(&mut self) -> Result<EchoStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let mut values = vec![self.parse_expression()?];

        while self.match_token(&TokenKind::Comma) {
            values.push(self.parse_expression()?);
        }

        self.expect(&TokenKind::Semi, "Expected ';' after echo statement")?;

        Ok(EchoStatement {
            values,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_return_statement(&mut self) -> Result<ReturnStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();

        let value = if !self.check(&TokenKind::Semi) && !self.check(&TokenKind::RBrace) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.expect(&TokenKind::Semi, "Expected ';' after return statement")?;

        Ok(ReturnStatement {
            value,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_if_statement(&mut self) -> Result<IfStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();

        self.expect(&TokenKind::LParen, "Expected '(' after 'if'")?;
        let condition = self.parse_expression()?;
        self.expect(&TokenKind::RParen, "Expected ')' after condition")?;

        let then_branch = self.parse_block_statement()?;

        let mut else_if_branches = Vec::new();
        while self.match_token(&TokenKind::Else) {
            if self.match_token(&TokenKind::If) {
                let (elseif_start_len, elseif_start_line, elseif_start_column, _) = self.previous_token_info();
                self.expect(&TokenKind::LParen, "Expected '(' after 'elseif'")?;
                let elseif_condition = self.parse_expression()?;
                self.expect(&TokenKind::RParen, "Expected ')' after condition")?;
                let elseif_body = self.parse_block_statement()?;

                else_if_branches.push(ElseIfBranch {
                    condition: elseif_condition,
                    body: elseif_body,
                    span: Span::new(
                        elseif_start_len,
                        self.previous().lexeme.len(),
                        elseif_start_line,
                        elseif_start_column,
                    ),
                });
            } else {
                let else_branch = Some(self.parse_block_statement()?);
                return Ok(IfStatement {
                    condition,
                    then_branch,
                    else_if_branches,
                    else_branch,
                    span: Span::new(
                        start_len,
                        self.previous().lexeme.len(),
                        start_line,
                        start_column,
                    ),
                });
            }
        }

        Ok(IfStatement {
            condition,
            then_branch,
            else_if_branches,
            else_branch: None,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_while_statement(&mut self) -> Result<WhileStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();

        self.expect(&TokenKind::LParen, "Expected '(' after 'while'")?;
        let condition = self.parse_expression()?;
        self.expect(&TokenKind::RParen, "Expected ')' after condition")?;

        let body = self.parse_block_statement()?;

        Ok(WhileStatement {
            condition,
            body,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_for_statement(&mut self) -> Result<ForStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();

        self.expect(&TokenKind::LParen, "Expected '(' after 'for'")?;

        let init = if !self.check(&TokenKind::Semi) {
            Some(Box::new(self.parse_statement()?.unwrap()))
        } else {
            None
        };

        self.expect(&TokenKind::Semi, "Expected ';' after init")?;

        let condition = if !self.check(&TokenKind::Semi) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.expect(&TokenKind::Semi, "Expected ';' after condition")?;

        let increment = if !self.check(&TokenKind::RParen) {
            Some(Box::new(self.parse_statement()?.unwrap()))
        } else {
            None
        };

        self.expect(&TokenKind::RParen, "Expected ')' after increment")?;

        let body = self.parse_block_statement()?;

        Ok(ForStatement {
            init,
            condition,
            increment,
            body,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_foreach_statement(&mut self) -> Result<ForEachStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();

        self.expect(&TokenKind::LParen, "Expected '(' after 'foreach'")?;

        let collection = self.parse_expression()?;

        self.expect(&TokenKind::As, "Expected 'as' in foreach")?;

        let first_var = self.parse_identifier()?;

        let (key, value) = if self.match_token(&TokenKind::DoubleArrow) {
            let second_var = self.parse_identifier()?;
            (Some(first_var), second_var)
        } else {
            (None, first_var)
        };

        self.expect(&TokenKind::RParen, "Expected ')' after foreach variables")?;

        let body = self.parse_block_statement()?;

        Ok(ForEachStatement {
            key,
            value,
            collection,
            body,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_block_statement(&mut self) -> Result<BlockStatement> {
        let start = self.expect(&TokenKind::LBrace, "Expected '{'")?;
        let start_len = start.lexeme.len();
        let start_line = start.line();
        let start_column = start.column();

        let mut statements = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
            if let Some(stmt) = self.parse_statement()? {
                statements.push(stmt);
            }
        }

        self.expect(&TokenKind::RBrace, "Expected '}'")?;

        Ok(BlockStatement {
            statements,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_function_declaration(&mut self) -> Result<FunctionDeclaration> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;
        let params = self.parse_parameters()?;

        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type_hint()?)
        } else {
            None
        };

        let body = self.parse_block_statement()?;

        Ok(FunctionDeclaration {
            name,
            params,
            return_type,
            body,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_async_function_declaration(&mut self) -> Result<AsyncFunctionDeclaration> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;
        let params = self.parse_parameters()?;

        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type_hint()?)
        } else {
            None
        };

        let body = self.parse_block_statement()?;

        Ok(AsyncFunctionDeclaration {
            name,
            params,
            return_type,
            body,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }
    
    fn parse_parameters(&mut self) -> Result<Vec<Parameter>> {
        let mut params = Vec::new();
        
        self.expect(&TokenKind::LParen, "Expected '('")?;
        
        if !self.check(&TokenKind::RParen) {
            params.push(self.parse_parameter()?);
            
            while self.match_token(&TokenKind::Comma) {
                if self.check(&TokenKind::RParen) {
                    break;
                }
                params.push(self.parse_parameter()?);
            }
        }
        
        self.expect(&TokenKind::RParen, "Expected ')'")?;
        
        Ok(params)
    }
    
    fn parse_parameter(&mut self) -> Result<Parameter> {
        let start_lexeme_len = self.peek().lexeme.len();
        let start_line = self.peek().line();
        let start_column = self.peek().column();

        let is_variadic = self.match_token(&TokenKind::Dot);

        let type_hint = if self.match_token(&TokenKind::Colon) || self.match_token(&TokenKind::Eq) {
            // Handle type hint or default value
            None
        } else if !self.check(&TokenKind::Comma) && !self.check(&TokenKind::RParen) {
            // Try to parse type hint
            let pos = self.current;
            if let Ok(hint) = self.parse_type_hint() {
                Some(hint)
            } else {
                self.current = pos;
                None
            }
        } else {
            None
        };

        let name = self.parse_identifier()?;

        let default = if self.match_token(&TokenKind::Eq) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(Parameter {
            name,
            type_hint,
            default,
            is_reference: false,
            is_variadic,
            span: Span::new(
                start_lexeme_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }
    
    fn parse_type_hint(&mut self) -> Result<TypeHint> {
        let token = self.advance();
        
        let hint = match &token.kind {
            TokenKind::Identifier(name) => match name.as_str() {
                "int" => TypeHint::Int,
                "float" => TypeHint::Float,
                "string" => TypeHint::String,
                "bool" => TypeHint::Bool,
                "array" => TypeHint::Array,
                "object" => TypeHint::Object,
                "callable" => TypeHint::Callable,
                "iterable" => TypeHint::Iterable,
                "void" => TypeHint::Void,
                "null" => TypeHint::Null,
                "mixed" => TypeHint::Mixed,
                _ => TypeHint::Named(Identifier {
                    name: name.clone(),
                    span: Span::new(
                        token.lexeme.len(),
                        token.lexeme.len(),
                        token.line(),
                        token.column(),
                    ),
                }),
            },
            _ => {
                return Err(ParseError::UnexpectedToken {
                    expected: "type hint".to_string(),
                    found: format!("{}", token.kind),
                    line: token.line(),
                    column: token.column(),
                })
            }
        };
        
        Ok(hint)
    }

    fn parse_class_declaration(&mut self) -> Result<ClassDeclaration> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;

        let extends = if self.match_token(&TokenKind::Extends) {
            Some(self.parse_identifier()?)
        } else {
            None
        };

        let implements = if self.match_token(&TokenKind::Implements) {
            let mut list = vec![self.parse_identifier()?];
            while self.match_token(&TokenKind::Comma) {
                list.push(self.parse_identifier()?);
            }
            list
        } else {
            Vec::new()
        };

        self.expect(&TokenKind::LBrace, "Expected '{' for class body")?;

        let mut members = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
            members.push(self.parse_class_member()?);
        }

        self.expect(&TokenKind::RBrace, "Expected '}' to close class")?;

        Ok(ClassDeclaration {
            name,
            extends,
            implements,
            members,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }
    
    fn parse_class_member(&mut self) -> Result<ClassMember> {
        // Simplified: parse methods and properties
        if self.match_token(&TokenKind::Function) {
            return Ok(ClassMember::Method(self.parse_method_declaration()?));
        }

        // For now, treat everything else as a property
        let start_lexeme_len = self.peek().lexeme.len();
        let start_line = self.peek().line();
        let start_column = self.peek().column();
        
        let visibility = if self.match_token(&TokenKind::Public) {
            Visibility::Public
        } else if self.match_token(&TokenKind::Private) {
            Visibility::Private
        } else if self.match_token(&TokenKind::Protected) {
            Visibility::Protected
        } else {
            Visibility::Public
        };

        let is_static = self.match_token(&TokenKind::Static);

        let name = self.parse_identifier()?;

        let default = if self.match_token(&TokenKind::Eq) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.expect(&TokenKind::Semi, "Expected ';' after property")?;

        Ok(ClassMember::Property(PropertyDeclaration {
            name,
            visibility,
            is_static,
            type_hint: None,
            default,
            span: Span::new(
                start_lexeme_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        }))
    }
    
    fn parse_method_declaration(&mut self) -> Result<MethodDeclaration> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;
        let params = self.parse_parameters()?;

        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type_hint()?)
        } else {
            None
        };

        let body = if !self.match_token(&TokenKind::Semi) {
            Some(self.parse_block_statement()?)
        } else {
            None
        };

        Ok(MethodDeclaration {
            name,
            visibility: Visibility::Public,
            is_static: false,
            is_abstract: body.is_none(),
            is_final: false,
            params,
            return_type,
            body,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_interface_declaration(&mut self) -> Result<InterfaceDeclaration> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;

        let extends = if self.match_token(&TokenKind::Extends) {
            let mut list = vec![self.parse_identifier()?];
            while self.match_token(&TokenKind::Comma) {
                list.push(self.parse_identifier()?);
            }
            list
        } else {
            Vec::new()
        };

        self.expect(&TokenKind::LBrace, "Expected '{' for interface body")?;

        let mut methods = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
            methods.push(self.parse_interface_method()?);
        }

        self.expect(&TokenKind::RBrace, "Expected '}' to close interface")?;

        Ok(InterfaceDeclaration {
            name,
            extends,
            methods,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_interface_method(&mut self) -> Result<InterfaceMethod> {
        let start_lexeme_len = self.peek().lexeme.len();
        let start_line = self.peek().line();
        let start_column = self.peek().column();

        self.match_token(&TokenKind::Public); // Optional visibility

        let name = self.parse_identifier()?;
        let params = self.parse_parameters()?;

        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type_hint()?)
        } else {
            None
        };

        self.expect(&TokenKind::Semi, "Expected ';' after interface method")?;

        Ok(InterfaceMethod {
            name,
            params,
            return_type,
            span: Span::new(
                start_lexeme_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_trait_declaration(&mut self) -> Result<TraitDeclaration> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;

        self.expect(&TokenKind::LBrace, "Expected '{' for trait body")?;

        let mut members = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
            members.push(self.parse_class_member()?);
        }

        self.expect(&TokenKind::RBrace, "Expected '}' to close trait")?;

        Ok(TraitDeclaration {
            name,
            members,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_namespace_declaration(&mut self) -> Result<NamespaceDeclaration> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;
        self.expect(&TokenKind::Semi, "Expected ';' after namespace")?;

        Ok(NamespaceDeclaration {
            name,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_use_statement(&mut self) -> Result<UseStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let name = self.parse_identifier()?;

        let alias = if self.match_token(&TokenKind::As) {
            Some(self.parse_identifier()?)
        } else {
            None
        };

        self.expect(&TokenKind::Semi, "Expected ';' after use statement")?;

        Ok(UseStatement {
            name,
            alias,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_break_statement(&mut self) -> Result<BreakStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        self.expect(&TokenKind::Semi, "Expected ';' after break")?;

        Ok(BreakStatement {
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_continue_statement(&mut self) -> Result<ContinueStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        self.expect(&TokenKind::Semi, "Expected ';' after continue")?;

        Ok(ContinueStatement {
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_throw_statement(&mut self) -> Result<ThrowStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let exception = self.parse_expression()?;
        self.expect(&TokenKind::Semi, "Expected ';' after throw")?;

        Ok(ThrowStatement {
            exception,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_try_statement(&mut self) -> Result<TryStatement> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        let try_block = self.parse_block_statement()?;

        let mut catch_blocks = Vec::new();
        while self.match_token(&TokenKind::Catch) {
            catch_blocks.push(self.parse_catch_block()?);
        }

        let finally_block = if self.match_token(&TokenKind::Finally) {
            Some(self.parse_block_statement()?)
        } else {
            None
        };

        Ok(TryStatement {
            try_block,
            catch_blocks,
            finally_block,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }

    fn parse_catch_block(&mut self) -> Result<CatchBlock> {
        let (start_len, start_line, start_column, _) = self.previous_token_info();
        self.expect(&TokenKind::LParen, "Expected '(' after catch")?;
        let exception_type = self.parse_identifier()?;
        let variable = self.parse_identifier()?;
        self.expect(&TokenKind::RParen, "Expected ')' after catch variable")?;
        let body = self.parse_block_statement()?;

        Ok(CatchBlock {
            exception_type,
            variable,
            body,
            span: Span::new(
                start_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }
    
    fn parse_expression_statement(&mut self) -> Result<ExpressionStatement> {
        let start_lexeme_len = self.peek().lexeme.len();
        let start_line = self.peek().line();
        let start_column = self.peek().column();
        
        let expression = self.parse_expression()?;
        self.expect(&TokenKind::Semi, "Expected ';' after expression")?;

        Ok(ExpressionStatement {
            expression,
            span: Span::new(
                start_lexeme_len,
                self.previous().lexeme.len(),
                start_line,
                start_column,
            ),
        })
    }
    
    // Expression parsing with precedence climbing
    fn parse_expression(&mut self) -> Result<Expression> {
        self.parse_assignment()
    }
    
    fn parse_assignment(&mut self) -> Result<Expression> {
        let left = self.parse_ternary()?;
        
        if self.match_any(&[
            TokenKind::Eq,
            TokenKind::PlusEq,
            TokenKind::MinusEq,
            TokenKind::StarEq,
            TokenKind::SlashEq,
            TokenKind::PercentEq,
            TokenKind::PowEq,
            TokenKind::ConcatEq,
            TokenKind::AndEq,
            TokenKind::OrEq,
        ]) {
            let operator = match &self.previous().kind {
                TokenKind::Eq => AssignmentOperator::Assign,
                TokenKind::PlusEq => AssignmentOperator::AddAssign,
                TokenKind::MinusEq => AssignmentOperator::SubtractAssign,
                TokenKind::StarEq => AssignmentOperator::MultiplyAssign,
                TokenKind::SlashEq => AssignmentOperator::DivideAssign,
                TokenKind::PercentEq => AssignmentOperator::ModuloAssign,
                TokenKind::PowEq => AssignmentOperator::PowerAssign,
                TokenKind::ConcatEq => AssignmentOperator::ConcatAssign,
                TokenKind::AndEq => AssignmentOperator::AndAssign,
                TokenKind::OrEq => AssignmentOperator::OrAssign,
                _ => unreachable!(),
            };
            
            let right = self.parse_assignment()?;
            
            return Ok(Expression::Assignment(AssignmentExpression {
                target: Box::new(left),
                operator,
                value: Box::new(right),
                span: Span::new(0, 0, 0, 0), // TODO: proper span
            }));
        }
        
        Ok(left)
    }
    
    fn parse_ternary(&mut self) -> Result<Expression> {
        let condition = self.parse_or()?;
        
        if self.match_token(&TokenKind::Question) {
            if self.match_token(&TokenKind::Colon) {
                // Short ternary: a ?: b
                let else_branch = self.parse_ternary()?;
                return Ok(Expression::Ternary(TernaryExpression {
                    condition: Box::new(condition),
                    then_branch: None,
                    else_branch: Box::new(else_branch),
                    span: Span::new(0, 0, 0, 0),
                }));
            }
            
            let then_branch = Some(Box::new(self.parse_expression()?));
            self.expect(&TokenKind::Colon, "Expected ':' in ternary")?;
            let else_branch = self.parse_ternary()?;
            
            return Ok(Expression::Ternary(TernaryExpression {
                condition: Box::new(condition),
                then_branch,
                else_branch: Box::new(else_branch),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        Ok(condition)
    }
    
    fn parse_or(&mut self) -> Result<Expression> {
        let mut left = self.parse_and()?;
        
        while self.match_token(&TokenKind::Or) {
            let operator = BinaryOperator::Or;
            let right = self.parse_and()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_and(&mut self) -> Result<Expression> {
        let mut left = self.parse_equality()?;
        
        while self.match_token(&TokenKind::And) {
            let operator = BinaryOperator::And;
            let right = self.parse_equality()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_equality(&mut self) -> Result<Expression> {
        let mut left = self.parse_comparison()?;
        
        while self.match_any(&[
            TokenKind::EqEq,
            TokenKind::EqEqEq,
            TokenKind::Neq,
            TokenKind::NeqEq,
        ]) {
            let operator = match &self.previous().kind {
                TokenKind::EqEq => BinaryOperator::Equal,
                TokenKind::EqEqEq => BinaryOperator::Identical,
                TokenKind::Neq => BinaryOperator::NotEqual,
                TokenKind::NeqEq => BinaryOperator::NotIdentical,
                _ => unreachable!(),
            };
            
            let right = self.parse_comparison()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_comparison(&mut self) -> Result<Expression> {
        let mut left = self.parse_concat()?;
        
        while self.match_any(&[
            TokenKind::Lt,
            TokenKind::Gt,
            TokenKind::Le,
            TokenKind::Ge,
            TokenKind::Spaceship,
        ]) {
            let operator = match &self.previous().kind {
                TokenKind::Lt => BinaryOperator::LessThan,
                TokenKind::Gt => BinaryOperator::GreaterThan,
                TokenKind::Le => BinaryOperator::LessThanOrEqual,
                TokenKind::Ge => BinaryOperator::GreaterThanOrEqual,
                TokenKind::Spaceship => BinaryOperator::Spaceship,
                _ => unreachable!(),
            };
            
            let right = self.parse_concat()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_concat(&mut self) -> Result<Expression> {
        let mut left = self.parse_term()?;
        
        while self.match_token(&TokenKind::Concat) {
            let operator = BinaryOperator::Concat;
            let right = self.parse_term()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_term(&mut self) -> Result<Expression> {
        let mut left = self.parse_factor()?;
        
        while self.match_any(&[TokenKind::Plus, TokenKind::Minus]) {
            let operator = match &self.previous().kind {
                TokenKind::Plus => BinaryOperator::Add,
                TokenKind::Minus => BinaryOperator::Subtract,
                _ => unreachable!(),
            };
            
            let right = self.parse_factor()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_factor(&mut self) -> Result<Expression> {
        let mut left = self.parse_power()?;
        
        while self.match_any(&[TokenKind::Star, TokenKind::Slash, TokenKind::Percent]) {
            let operator = match &self.previous().kind {
                TokenKind::Star => BinaryOperator::Multiply,
                TokenKind::Slash => BinaryOperator::Divide,
                TokenKind::Percent => BinaryOperator::Modulo,
                _ => unreachable!(),
            };
            
            let right = self.parse_power()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_power(&mut self) -> Result<Expression> {
        let mut left = self.parse_unary()?;
        
        while self.match_token(&TokenKind::Pow) {
            let operator = BinaryOperator::Power;
            let right = self.parse_unary()?;
            left = Expression::Binary(BinaryExpression {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(left)
    }
    
    fn parse_unary(&mut self) -> Result<Expression> {
        if self.match_any(&[TokenKind::Minus, TokenKind::Not, TokenKind::Tilde]) {
            let operator = match &self.previous().kind {
                TokenKind::Minus => UnaryOperator::Negate,
                TokenKind::Not => UnaryOperator::Not,
                TokenKind::Tilde => UnaryOperator::BitwiseNot,
                _ => unreachable!(),
            };
            
            let operand = self.parse_unary()?;
            return Ok(Expression::Unary(UnaryExpression {
                operator,
                operand: Box::new(operand),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if self.match_any(&[TokenKind::Inc, TokenKind::Dec]) {
            let operator = match &self.previous().kind {
                TokenKind::Inc => UnaryOperator::PreIncrement,
                TokenKind::Dec => UnaryOperator::PreDecrement,
                _ => unreachable!(),
            };
            
            let operand = self.parse_unary()?;
            return Ok(Expression::Unary(UnaryExpression {
                operator,
                operand: Box::new(operand),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        self.parse_call()
    }
    
    fn parse_call(&mut self) -> Result<Expression> {
        let mut expr = self.parse_primary()?;
        
        loop {
            if self.match_token(&TokenKind::LParen) {
                let mut arguments = Vec::new();
                if !self.check(&TokenKind::RParen) {
                    arguments.push(self.parse_expression()?);
                    while self.match_token(&TokenKind::Comma) {
                        arguments.push(self.parse_expression()?);
                    }
                }
                self.expect(&TokenKind::RParen, "Expected ')' after arguments")?;
                
                expr = match expr {
                    Expression::PropertyAccess(pa) => {
                        Expression::MethodCall(MethodCallExpression {
                            object: pa.object,
                            method: pa.property,
                            arguments,
                            span: Span::new(0, 0, 0, 0),
                        })
                    }
                    _ => Expression::Call(CallExpression {
                        callee: Box::new(expr),
                        arguments,
                        span: Span::new(0, 0, 0, 0),
                    }),
                };
            } else if self.match_token(&TokenKind::LBracket) {
                let index = self.parse_expression()?;
                self.expect(&TokenKind::RBracket, "Expected ']' after index")?;
                
                expr = Expression::ArrayAccess(ArrayAccessExpression {
                    array: Box::new(expr),
                    index: Box::new(index),
                    span: Span::new(0, 0, 0, 0),
                });
            } else if self.match_token(&TokenKind::Dot) {
                let property = self.parse_identifier()?;
                expr = Expression::PropertyAccess(PropertyAccessExpression {
                    object: Box::new(expr),
                    property,
                    span: Span::new(0, 0, 0, 0),
                });
            } else if self.match_token(&TokenKind::Arrow) {
                let property = self.parse_identifier()?;
                expr = Expression::PropertyAccess(PropertyAccessExpression {
                    object: Box::new(expr),
                    property,
                    span: Span::new(0, 0, 0, 0),
                });
            } else if self.match_token(&TokenKind::QuestionQuestion) {
                let right = self.parse_unary()?;
                expr = Expression::NullCoalescing(NullCoalescingExpression {
                    left: Box::new(expr),
                    right: Box::new(right),
                    span: Span::new(0, 0, 0, 0),
                });
            } else {
                break;
            }
        }
        
        // Handle post-increment/decrement
        if self.match_any(&[TokenKind::Inc, TokenKind::Dec]) {
            let operator = match &self.previous().kind {
                TokenKind::Inc => UnaryOperator::PostIncrement,
                TokenKind::Dec => UnaryOperator::PostDecrement,
                _ => unreachable!(),
            };
            
            expr = Expression::Unary(UnaryExpression {
                operator,
                operand: Box::new(expr),
                span: Span::new(0, 0, 0, 0),
            });
        }
        
        Ok(expr)
    }
    
    fn parse_primary(&mut self) -> Result<Expression> {
        if self.match_token(&TokenKind::True) {
            return Ok(Expression::Literal(Literal {
                value: LiteralValue::Boolean(true),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if self.match_token(&TokenKind::False) {
            return Ok(Expression::Literal(Literal {
                value: LiteralValue::Boolean(false),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if self.match_token(&TokenKind::Null) {
            return Ok(Expression::Literal(Literal {
                value: LiteralValue::Null,
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if let TokenKind::Integer(value) = self.peek().kind.clone() {
            self.advance();
            return Ok(Expression::Literal(Literal {
                value: LiteralValue::Integer(value),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if let TokenKind::Float(value) = self.peek().kind.clone() {
            self.advance();
            return Ok(Expression::Literal(Literal {
                value: LiteralValue::Float(value),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if let TokenKind::String(value) = self.peek().kind.clone() {
            self.advance();
            return Ok(Expression::Literal(Literal {
                value: LiteralValue::String(value),
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if self.match_token(&TokenKind::LBracket) {
            let mut elements = Vec::new();
            if !self.check(&TokenKind::RBracket) {
                elements.push(self.parse_expression()?);
                while self.match_token(&TokenKind::Comma) {
                    if self.check(&TokenKind::RBracket) {
                        break;
                    }
                    elements.push(self.parse_expression()?);
                }
            }
            self.expect(&TokenKind::RBracket, "Expected ']' to close array")?;
            
            return Ok(Expression::Array(ArrayLiteral {
                elements,
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if self.match_token(&TokenKind::LParen) {
            let expr = self.parse_expression()?;
            self.expect(&TokenKind::RParen, "Expected ')' to close grouping")?;
            return Ok(expr);
        }
        
        if self.match_token(&TokenKind::New) {
            let class = self.parse_identifier()?;
            let arguments = if self.match_token(&TokenKind::LParen) {
                let mut args = Vec::new();
                if !self.check(&TokenKind::RParen) {
                    args.push(self.parse_expression()?);
                    while self.match_token(&TokenKind::Comma) {
                        args.push(self.parse_expression()?);
                    }
                }
                self.expect(&TokenKind::RParen, "Expected ')' after arguments")?;
                args
            } else {
                Vec::new()
            };
            
            return Ok(Expression::New(NewExpression {
                class,
                arguments,
                span: Span::new(0, 0, 0, 0),
            }));
        }
        
        if let TokenKind::Identifier(name) = self.peek().kind.clone() {
            let token = self.advance().clone();
            let ident = Identifier {
                name: if name.starts_with('$') {
                    name // Keep $ for variables
                } else {
                    name
                },
                span: Span::new(
                    token.lexeme.len(),
                    token.lexeme.len(),
                    token.line(),
                    token.column(),
                ),
            };
            return Ok(Expression::Identifier(ident));
        }
        
        let token = self.peek();
        Err(ParseError::UnexpectedToken {
            expected: "expression".to_string(),
            found: format!("{}", token.kind),
            line: token.line(),
            column: token.column(),
        })
    }
    
    fn parse_identifier(&mut self) -> Result<Identifier> {
        let token = self.advance();
        
        let name = match &token.kind {
            TokenKind::Identifier(n) => n.clone(),
            _ => {
                return Err(ParseError::UnexpectedToken {
                    expected: "identifier".to_string(),
                    found: format!("{}", token.kind),
                    line: token.line(),
                    column: token.column(),
                })
            }
        };
        
        Ok(Identifier {
            name,
            span: Span::new(
                token.lexeme.len(),
                token.lexeme.len(),
                token.line(),
                token.column(),
            ),
        })
    }
}
