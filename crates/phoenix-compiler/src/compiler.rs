//! Compiler that transforms AST into bytecode

use phoenix_parser::ast::*;
use crate::bytecode::{Bytecode, Constant, Instruction, OpCode};

/// Compiler error types
#[derive(Debug, Clone)]
pub enum CompilerError {
    SyntaxError(String),
    TypeError(String),
    UndefinedVariable(String),
    UndefinedFunction(String),
}

impl std::fmt::Display for CompilerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompilerError::SyntaxError(msg) => write!(f, "Syntax error: {}", msg),
            CompilerError::TypeError(msg) => write!(f, "Type error: {}", msg),
            CompilerError::UndefinedVariable(name) => write!(f, "Undefined variable: {}", name),
            CompilerError::UndefinedFunction(name) => write!(f, "Undefined function: {}", name),
        }
    }
}

pub type CompileResult<T> = Result<T, CompilerError>;

/// Function scope for compilation
#[derive(Debug)]
struct FunctionScope {
    #[allow(dead_code)]
    name: String,
    locals: Vec<String>,
    #[allow(dead_code)]
    upvalues: Vec<String>,
    #[allow(dead_code)]
    arity: usize,
}

impl FunctionScope {
    fn new(name: String, arity: usize) -> Self {
        Self {
            name,
            locals: Vec::new(),
            upvalues: Vec::new(),
            arity,
        }
    }
    
    fn add_local(&mut self, name: String) -> usize {
        let index = self.locals.len();
        self.locals.push(name);
        index
    }
    
    fn resolve_local(&self, name: &str) -> Option<usize> {
        self.locals.iter().position(|n| n == name)
    }
}

/// Compiler for Phoenix language
pub struct Compiler {
    bytecode: Bytecode,
    scopes: Vec<FunctionScope>,
    current_loop_start: Option<usize>,
    current_loop_end: Option<usize>,
}

impl Compiler {
    pub fn new() -> Self {
        let mut compiler = Self {
            bytecode: Bytecode::new(),
            scopes: Vec::new(),
            current_loop_start: None,
            current_loop_end: None,
        };
        
        // Start with global scope
        compiler.scopes.push(FunctionScope::new("<script>".to_string(), 0));
        
        compiler
    }
    
    pub fn compile(mut self, program: &Program) -> CompileResult<Bytecode> {
        for statement in &program.statements {
            self.compile_statement(statement)?;
        }
        
        // Add implicit return at the end
        self.bytecode.add_instruction(Instruction::new(OpCode::ReturnVoid));

        Ok(self.bytecode)
    }

    #[allow(dead_code)]
    fn current_scope(&self) -> &FunctionScope {
        self.scopes.last().unwrap()
    }

    fn current_scope_mut(&mut self) -> &mut FunctionScope {
        self.scopes.last_mut().unwrap()
    }
    
    fn resolve_variable(&self, name: &str) -> Option<(usize, bool)> {
        // Search from innermost to outermost scope
        for (scope_idx, scope) in self.scopes.iter().enumerate().rev() {
            if let Some(local_idx) = scope.resolve_local(name) {
                return Some((local_idx, scope_idx == self.scopes.len() - 1));
            }
        }
        None
    }
    
    fn emit(&mut self, opcode: OpCode) -> usize {
        self.bytecode.add_instruction(Instruction::new(opcode))
    }
    
    fn emit_with_operand(&mut self, opcode: OpCode, operand: i32) -> usize {
        self.bytecode.add_instruction(Instruction::with_operand(opcode, operand))
    }
    
    fn emit_constant(&mut self, constant: Constant) -> usize {
        let index = self.bytecode.add_constant(constant);
        self.emit_with_operand(OpCode::LoadConst, index as i32);
        index
    }
    
    fn patch_jump(&mut self, offset: usize) {
        let target = self.bytecode.instructions.len();
        self.bytecode.patch_jump(offset, target);
    }
    
    fn patch_jump_forward(&mut self, offset: usize, target: usize) {
        self.bytecode.patch_jump(offset, target);
    }
    
    fn emit_jump(&mut self, opcode: OpCode) -> usize {
        self.emit_with_operand(opcode, 0); // Placeholder, will be patched
        self.bytecode.instructions.len() - 1
    }
    
    fn compile_statement(&mut self, statement: &Statement) -> CompileResult<()> {
        match statement {
            Statement::Let(let_stmt) => self.compile_let(let_stmt)?,
            Statement::Expression(expr_stmt) => {
                self.compile_expression(&expr_stmt.expression)?;
                self.emit(OpCode::Pop);
            }
            Statement::Return(ret_stmt) => self.compile_return(ret_stmt)?,
            Statement::If(if_stmt) => self.compile_if(if_stmt)?,
            Statement::While(while_stmt) => self.compile_while(while_stmt)?,
            Statement::For(for_stmt) => self.compile_for(for_stmt)?,
            Statement::Block(block_stmt) => self.compile_block(block_stmt)?,
            Statement::Function(func_stmt) => self.compile_function(func_stmt)?,
            Statement::Echo(echo_stmt) => self.compile_echo(echo_stmt)?,
            Statement::Break(_) => self.compile_break()?,
            Statement::Continue(_) => self.compile_continue()?,
            
            // TODO: Implement remaining statement types
            Statement::AsyncFunction(_)
            | Statement::Class(_)
            | Statement::Interface(_)
            | Statement::Trait(_)
            | Statement::Namespace(_)
            | Statement::Use(_)
            | Statement::ForEach(_)
            | Statement::Throw(_)
            | Statement::Try(_) => {
                // Stub for now
            }
        }
        
        Ok(())
    }
    
    fn compile_let(&mut self, let_stmt: &LetStatement) -> CompileResult<()> {
        // Compile the value if present
        if let Some(value) = &let_stmt.value {
            self.compile_expression(value)?;
        } else {
            self.emit(OpCode::LoadNull);
        }
        
        // Store in local variable
        let index = self.current_scope_mut().add_local(let_stmt.name.name.clone());
        self.emit_with_operand(OpCode::StoreLocal, index as i32);
        
        Ok(())
    }
    
    fn compile_return(&mut self, ret_stmt: &ReturnStatement) -> CompileResult<()> {
        if let Some(value) = &ret_stmt.value {
            self.compile_expression(value)?;
            self.emit(OpCode::Return);
        } else {
            self.emit(OpCode::ReturnVoid);
        }
        
        Ok(())
    }
    
    fn compile_if(&mut self, if_stmt: &IfStatement) -> CompileResult<()> {
        // Compile condition
        self.compile_expression(&if_stmt.condition)?;
        
        // Jump to else/end if false
        let jump_to_else = self.emit_jump(OpCode::JumpIfFalse);
        
        // Compile then branch
        self.compile_block(&if_stmt.then_branch)?;
        
        // Jump to end
        let jump_to_end = self.emit_jump(OpCode::Jump);
        
        // Patch jump to else
        self.patch_jump(jump_to_else);
        
        // Compile else-if branches
        for elseif in &if_stmt.else_if_branches {
            self.compile_expression(&elseif.condition)?;
            let jump_to_next = self.emit_jump(OpCode::JumpIfFalse);
            self.compile_block(&elseif.body)?;
            let jump_to_end2 = self.emit_jump(OpCode::Jump);
            self.patch_jump(jump_to_next);
            self.patch_jump(jump_to_end2);
        }
        
        // Compile else branch
        if let Some(else_branch) = &if_stmt.else_branch {
            self.compile_block(else_branch)?;
        }
        
        // Patch jump to end
        self.patch_jump(jump_to_end);
        
        Ok(())
    }
    
    fn compile_while(&mut self, while_stmt: &WhileStatement) -> CompileResult<()> {
        let loop_start = self.bytecode.instructions.len();
        
        // Compile condition
        self.compile_expression(&while_stmt.condition)?;
        
        // Jump to end if false
        let jump_to_end = self.emit_jump(OpCode::JumpIfFalse);
        
        // Save loop context
        let prev_loop_start = self.current_loop_start;
        let prev_loop_end = self.current_loop_end;
        self.current_loop_start = Some(loop_start);
        self.current_loop_end = Some(0); // Will be patched
        
        // Compile body
        self.compile_block(&while_stmt.body)?;
        
        // Loop back
        self.emit_with_operand(OpCode::Loop, loop_start as i32);
        
        // Patch jump to end
        let loop_end = self.bytecode.instructions.len();
        self.patch_jump_forward(jump_to_end, loop_end);
        
        // Restore loop context
        self.current_loop_start = prev_loop_start;
        self.current_loop_end = prev_loop_end;
        
        Ok(())
    }
    
    fn compile_for(&mut self, for_stmt: &ForStatement) -> CompileResult<()> {
        // Compile init
        if let Some(init) = &for_stmt.init {
            self.compile_statement(init)?;
        }
        
        let loop_start = self.bytecode.instructions.len();
        
        // Compile condition
        if let Some(condition) = &for_stmt.condition {
            self.compile_expression(condition)?;
            let jump_to_end = self.emit_jump(OpCode::JumpIfFalse);
            
            // Save loop context
            let prev_loop_start = self.current_loop_start;
            let prev_loop_end = self.current_loop_end;
            self.current_loop_start = Some(loop_start);
            self.current_loop_end = Some(0);
            
            // Compile body
            self.compile_block(&for_stmt.body)?;
            
            // Compile increment
            if let Some(increment) = &for_stmt.increment {
                self.compile_statement(increment)?;
            }
            
            // Loop back
            self.emit_with_operand(OpCode::Loop, loop_start as i32);
            
            // Patch jumps
            let loop_end = self.bytecode.instructions.len();
            self.patch_jump_forward(jump_to_end, loop_end);
            
            // Restore loop context
            self.current_loop_start = prev_loop_start;
            self.current_loop_end = prev_loop_end;
        }
        
        Ok(())
    }
    
    fn compile_block(&mut self, block: &BlockStatement) -> CompileResult<()> {
        // Create new scope for block
        self.scopes.push(FunctionScope::new("<block>".to_string(), 0));
        
        for statement in &block.statements {
            self.compile_statement(statement)?;
        }
        
        // Pop scope
        self.scopes.pop();
        
        Ok(())
    }
    
    fn compile_function(&mut self, func: &FunctionDeclaration) -> CompileResult<()> {
        // Create new scope for function
        let mut func_scope = FunctionScope::new(func.name.name.clone(), func.params.len());
        
        // Add parameters as locals
        for param in &func.params {
            func_scope.add_local(param.name.name.clone());
        }
        
        self.scopes.push(func_scope);
        
        // Compile function body
        self.compile_block(&func.body)?;
        
        // Add implicit return if needed
        if let Some(last_stmt) = func.body.statements.last() {
            if !matches!(last_stmt, Statement::Return(_)) {
                self.emit(OpCode::ReturnVoid);
            }
        } else {
            self.emit(OpCode::ReturnVoid);
        }
        
        // Pop function scope
        self.scopes.pop();
        
        Ok(())
    }
    
    fn compile_echo(&mut self, echo: &EchoStatement) -> CompileResult<()> {
        for value in echo.values.iter() {
            self.compile_expression(value)?;
            self.emit(OpCode::Pop); // For now, just pop the printed value
        }
        
        Ok(())
    }
    
    fn compile_break(&mut self) -> CompileResult<()> {
        if let Some(_loop_end) = self.current_loop_end {
            self.emit_jump(OpCode::Jump);
            // Will be patched when loop ends
        } else {
            return Err(CompilerError::SyntaxError(
                "break statement outside of loop".to_string(),
            ));
        }
        
        Ok(())
    }
    
    fn compile_continue(&mut self) -> CompileResult<()> {
        if let Some(loop_start) = self.current_loop_start {
            self.emit_with_operand(OpCode::Loop, loop_start as i32);
        } else {
            return Err(CompilerError::SyntaxError(
                "continue statement outside of loop".to_string(),
            ));
        }
        
        Ok(())
    }
    
    fn compile_expression(&mut self, expr: &Expression) -> CompileResult<()> {
        match expr {
            Expression::Literal(literal) => self.compile_literal(literal)?,
            Expression::Identifier(ident) => self.compile_identifier(ident)?,
            Expression::Binary(binary) => self.compile_binary(binary)?,
            Expression::Unary(unary) => self.compile_unary(unary)?,
            Expression::Assignment(assign) => self.compile_assignment(assign)?,
            Expression::Call(call) => self.compile_call(call)?,
            Expression::Array(array) => self.compile_array(array)?,
            
            // TODO: Implement remaining expression types
            Expression::MethodCall(_)
            | Expression::PropertyAccess(_)
            | Expression::ArrayAccess(_)
            | Expression::AssociativeArray(_)
            | Expression::AnonymousFunction(_)
            | Expression::AsyncAnonymousFunction(_)
            | Expression::New(_)
            | Expression::Ternary(_)
            | Expression::NullCoalescing(_)
            | Expression::InstanceOf(_)
            | Expression::Cast(_)
            | Expression::Match(_)
            | Expression::ArrowFunction(_) => {
                // Stub for now - emit null
                self.emit(OpCode::LoadNull);
            }
        }
        
        Ok(())
    }
    
    fn compile_literal(&mut self, literal: &Literal) -> CompileResult<()> {
        match &literal.value {
            LiteralValue::Integer(value) => {
                self.emit_constant(Constant::Integer(*value));
            }
            LiteralValue::Float(value) => {
                self.emit_constant(Constant::Float(*value));
            }
            LiteralValue::String(value) => {
                self.emit_constant(Constant::String(value.clone()));
            }
            LiteralValue::Boolean(true) => {
                self.emit(OpCode::LoadTrue);
            }
            LiteralValue::Boolean(false) => {
                self.emit(OpCode::LoadFalse);
            }
            LiteralValue::Null => {
                self.emit(OpCode::LoadNull);
            }
        }
        
        Ok(())
    }
    
    fn compile_identifier(&mut self, ident: &Identifier) -> CompileResult<()> {
        let name = &ident.name;
        
        // Check if it's a variable (starts with $)
        if name.starts_with('$') {
            let var_name = name.trim_start_matches('$');
            if let Some((index, is_local)) = self.resolve_variable(var_name) {
                if is_local {
                    self.emit_with_operand(OpCode::LoadLocal, index as i32);
                } else {
                    // Handle upvalue or global
                    self.emit_with_operand(OpCode::LoadGlobal, index as i32);
                }
            } else {
                // Treat as global
                let index = self.current_scope_mut().add_local(var_name.to_string());
                self.emit_with_operand(OpCode::LoadGlobal, index as i32);
            }
        } else {
            // Could be a constant or class name - for now treat as string
            self.emit_constant(Constant::String(name.clone()));
        }
        
        Ok(())
    }
    
    fn compile_binary(&mut self, binary: &BinaryExpression) -> CompileResult<()> {
        self.compile_expression(&binary.left)?;
        self.compile_expression(&binary.right)?;
        
        let opcode = match binary.operator {
            BinaryOperator::Add => OpCode::Add,
            BinaryOperator::Subtract => OpCode::Subtract,
            BinaryOperator::Multiply => OpCode::Multiply,
            BinaryOperator::Divide => OpCode::Divide,
            BinaryOperator::Modulo => OpCode::Modulo,
            BinaryOperator::Power => OpCode::Power,
            BinaryOperator::Concat => OpCode::Concat,
            BinaryOperator::Equal => OpCode::Equal,
            BinaryOperator::NotEqual => OpCode::NotEqual,
            BinaryOperator::Identical => OpCode::Identical,
            BinaryOperator::NotIdentical => OpCode::NotIdentical,
            BinaryOperator::LessThan => OpCode::Less,
            BinaryOperator::GreaterThan => OpCode::Greater,
            BinaryOperator::LessThanOrEqual => OpCode::LessEqual,
            BinaryOperator::GreaterThanOrEqual => OpCode::GreaterEqual,
            BinaryOperator::And => OpCode::And,
            BinaryOperator::Or => OpCode::Or,
            BinaryOperator::Xor => OpCode::Xor,
            BinaryOperator::BitwiseAnd => OpCode::BitwiseAnd,
            BinaryOperator::BitwiseOr => OpCode::BitwiseOr,
            BinaryOperator::BitwiseXor => OpCode::BitwiseXor,
            BinaryOperator::ShiftLeft => OpCode::ShiftLeft,
            BinaryOperator::ShiftRight => OpCode::ShiftRight,
            BinaryOperator::Spaceship => OpCode::Spaceship,
        };
        
        self.emit(opcode);
        
        Ok(())
    }
    
    fn compile_unary(&mut self, unary: &UnaryExpression) -> CompileResult<()> {
        self.compile_expression(&unary.operand)?;
        
        let opcode = match unary.operator {
            UnaryOperator::Negate => OpCode::Negate,
            UnaryOperator::Not => OpCode::Not,
            UnaryOperator::BitwiseNot => OpCode::BitwiseNot,
            UnaryOperator::PreIncrement | UnaryOperator::PostIncrement => OpCode::Inc,
            UnaryOperator::PreDecrement | UnaryOperator::PostDecrement => OpCode::Dec,
        };
        
        self.emit(opcode);
        
        Ok(())
    }
    
    fn compile_assignment(&mut self, assign: &AssignmentExpression) -> CompileResult<()> {
        self.compile_expression(&assign.value)?;
        
        if let Expression::Identifier(ident) = &*assign.target {
            let name = &ident.name;
            if name.starts_with('$') {
                let var_name = name.trim_start_matches('$');
                if let Some((index, is_local)) = self.resolve_variable(var_name) {
                    if is_local {
                        self.emit_with_operand(OpCode::StoreLocal, index as i32);
                    } else {
                        self.emit_with_operand(OpCode::StoreGlobal, index as i32);
                    }
                } else {
                    // Create new local
                    let index = self.current_scope_mut().add_local(var_name.to_string());
                    self.emit_with_operand(OpCode::StoreLocal, index as i32);
                }
            }
        }
        
        Ok(())
    }
    
    fn compile_call(&mut self, call: &CallExpression) -> CompileResult<()> {
        // Compile arguments
        for arg in &call.arguments {
            self.compile_expression(arg)?;
        }
        
        // Compile callee
        self.compile_expression(&call.callee)?;
        
        // Emit call instruction
        self.emit_with_operand(OpCode::Call, call.arguments.len() as i32);
        
        Ok(())
    }
    
    fn compile_array(&mut self, array: &ArrayLiteral) -> CompileResult<()> {
        self.emit_with_operand(OpCode::NewArray, array.elements.len() as i32);
        
        for element in &array.elements {
            self.compile_expression(element)?;
            self.emit(OpCode::ArrayPush);
        }
        
        Ok(())
    }
}

impl Default for Compiler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phoenix_parser::{Lexer, Parser};
    
    #[test]
    fn test_compile_simple_program() {
        let source = r#"
            let $x = 10;
            let $y = 20;
            let $z = $x + $y;
        "#;
        
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();
        
        let parser = Parser::new(tokens);
        let program = parser.parse().unwrap();
        
        let compiler = Compiler::new();
        let bytecode = compiler.compile(&program).unwrap();
        
        assert!(!bytecode.instructions.is_empty());
        assert!(bytecode.constants.len() >= 2); // At least 10 and 20
    }
    
    #[test]
    fn test_compile_function() {
        let source = r#"
            fn add($a, $b) {
                return $a + $b;
            }
        "#;
        
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();
        
        let parser = Parser::new(tokens);
        let program = parser.parse().unwrap();
        
        let compiler = Compiler::new();
        let bytecode = compiler.compile(&program).unwrap();
        
        assert!(!bytecode.instructions.is_empty());
    }
}
