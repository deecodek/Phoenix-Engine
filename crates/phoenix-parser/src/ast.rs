//! Abstract Syntax Tree (AST) node definitions for Phoenix language

use serde::{Deserialize, Serialize};

/// Position in source code for error reporting
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, column: usize) -> Self {
        Self { start, end, line, column }
    }
}

/// A program is a collection of statements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub statements: Vec<Statement>,
    pub span: Span,
}

/// Statements in Phoenix language
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Statement {
    /// Variable declaration: `let x = expr;`
    Let(LetStatement),
    /// Expression statement: `expr;`
    Expression(ExpressionStatement),
    /// Return statement: `return expr;`
    Return(ReturnStatement),
    /// If statement: `if (cond) { ... } else { ... }`
    If(IfStatement),
    /// While loop: `while (cond) { ... }`
    While(WhileStatement),
    /// For loop: `for (let i = 0; i < 10; i++) { ... }`
    For(ForStatement),
    /// For-each loop: `for (item in collection) { ... }`
    ForEach(ForEachStatement),
    /// Block statement: `{ ... }`
    Block(BlockStatement),
    /// Function declaration: `fn name(params): Type { ... }`
    Function(FunctionDeclaration),
    /// Async function declaration: `async fn name(params): Type { ... }`
    AsyncFunction(AsyncFunctionDeclaration),
    /// Class declaration: `class Name { ... }`
    Class(ClassDeclaration),
    /// Interface declaration: `interface Name { ... }`
    Interface(InterfaceDeclaration),
    /// Trait declaration: `trait Name { ... }`
    Trait(TraitDeclaration),
    /// Namespace declaration: `namespace Name;`
    Namespace(NamespaceDeclaration),
    /// Use statement: `use Name;`
    Use(UseStatement),
    /// Echo statement: `echo expr;`
    Echo(EchoStatement),
    /// Break statement: `break;`
    Break(BreakStatement),
    /// Continue statement: `continue;`
    Continue(ContinueStatement),
    /// Throw statement: `throw expr;`
    Throw(ThrowStatement),
    /// Try-catch-finally: `try { ... } catch (e) { ... } finally { ... }`
    Try(TryStatement),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LetStatement {
    pub name: Identifier,
    pub type_annotation: Option<TypeHint>,
    pub value: Option<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionStatement {
    pub expression: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReturnStatement {
    pub value: Option<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IfStatement {
    pub condition: Expression,
    pub then_branch: BlockStatement,
    pub else_if_branches: Vec<ElseIfBranch>,
    pub else_branch: Option<BlockStatement>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElseIfBranch {
    pub condition: Expression,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhileStatement {
    pub condition: Expression,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForStatement {
    pub init: Option<Box<Statement>>,
    pub condition: Option<Expression>,
    pub increment: Option<Box<Statement>>,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForEachStatement {
    pub key: Option<Identifier>,
    pub value: Identifier,
    pub collection: Expression,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockStatement {
    pub statements: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDeclaration {
    pub name: Identifier,
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeHint>,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncFunctionDeclaration {
    pub name: Identifier,
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeHint>,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub name: Identifier,
    pub type_hint: Option<TypeHint>,
    pub default: Option<Expression>,
    pub is_reference: bool,
    pub is_variadic: bool,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassDeclaration {
    pub name: Identifier,
    pub extends: Option<Identifier>,
    pub implements: Vec<Identifier>,
    pub members: Vec<ClassMember>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClassMember {
    Property(PropertyDeclaration),
    Method(MethodDeclaration),
    Constant(ConstantDeclaration),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyDeclaration {
    pub name: Identifier,
    pub visibility: Visibility,
    pub is_static: bool,
    pub type_hint: Option<TypeHint>,
    pub default: Option<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodDeclaration {
    pub name: Identifier,
    pub visibility: Visibility,
    pub is_static: bool,
    pub is_abstract: bool,
    pub is_final: bool,
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeHint>,
    pub body: Option<BlockStatement>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Visibility {
    Public,
    Private,
    Protected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceDeclaration {
    pub name: Identifier,
    pub extends: Vec<Identifier>,
    pub methods: Vec<InterfaceMethod>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceMethod {
    pub name: Identifier,
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeHint>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitDeclaration {
    pub name: Identifier,
    pub members: Vec<ClassMember>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamespaceDeclaration {
    pub name: Identifier,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UseStatement {
    pub name: Identifier,
    pub alias: Option<Identifier>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EchoStatement {
    pub values: Vec<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakStatement {
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinueStatement {
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThrowStatement {
    pub exception: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TryStatement {
    pub try_block: BlockStatement,
    pub catch_blocks: Vec<CatchBlock>,
    pub finally_block: Option<BlockStatement>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatchBlock {
    pub exception_type: Identifier,
    pub variable: Identifier,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstantDeclaration {
    pub name: Identifier,
    pub value: Expression,
    pub span: Span,
}

/// Expressions in Phoenix language
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Expression {
    /// Literal value
    Literal(Literal),
    /// Variable reference
    Identifier(Identifier),
    /// Binary operation: `a + b`
    Binary(BinaryExpression),
    /// Unary operation: `-a`, `!a`
    Unary(UnaryExpression),
    /// Assignment: `a = b`
    Assignment(AssignmentExpression),
    /// Function call: `fn(args)`
    Call(CallExpression),
    /// Method call: `obj.method()`
    MethodCall(MethodCallExpression),
    /// Property access: `obj.property`
    PropertyAccess(PropertyAccessExpression),
    /// Array access: `arr[index]`
    ArrayAccess(ArrayAccessExpression),
    /// Array literal: `[1, 2, 3]`
    Array(ArrayLiteral),
    /// Associative array: `{"key": value}`
    AssociativeArray(AssociativeArrayLiteral),
    /// Anonymous function: `fn(x) { ... }`
    AnonymousFunction(AnonymousFunction),
    /// Async anonymous function: `async fn(x) { ... }`
    AsyncAnonymousFunction(AsyncAnonymousFunction),
    /// New instance: `new Class(args)`
    New(NewExpression),
    /// Ternary: `cond ? a : b`
    Ternary(TernaryExpression),
    /// Null coalescing: `a ?? b`
    NullCoalescing(NullCoalescingExpression),
    /// Instanceof: `obj instanceof Class`
    InstanceOf(InstanceOfExpression),
    /// Cast: `(int) value`
    Cast(CastExpression),
    /// Match expression: `match (expr) { case x => y }`
    Match(MatchExpression),
    /// Arrow function: `fn(x) => expr`
    ArrowFunction(ArrowFunction),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Literal {
    pub value: LiteralValue,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LiteralValue {
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identifier {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinaryExpression {
    pub left: Box<Expression>,
    pub operator: BinaryOperator,
    pub right: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinaryOperator {
    // Arithmetic
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
    Concat,
    
    // Comparison
    Equal,
    NotEqual,
    Identical,
    NotIdentical,
    LessThan,
    GreaterThan,
    LessThanOrEqual,
    GreaterThanOrEqual,
    Spaceship,
    
    // Logical
    And,
    Or,
    Xor,
    
    // Bitwise
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    ShiftLeft,
    ShiftRight,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnaryExpression {
    pub operator: UnaryOperator,
    pub operand: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Negate,
    Not,
    BitwiseNot,
    PreIncrement,
    PreDecrement,
    PostIncrement,
    PostDecrement,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentExpression {
    pub target: Box<Expression>,
    pub operator: AssignmentOperator,
    pub value: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssignmentOperator {
    Assign,
    AddAssign,
    SubtractAssign,
    MultiplyAssign,
    DivideAssign,
    ModuloAssign,
    PowerAssign,
    ConcatAssign,
    AndAssign,
    OrAssign,
    XorAssign,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallExpression {
    pub callee: Box<Expression>,
    pub arguments: Vec<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodCallExpression {
    pub object: Box<Expression>,
    pub method: Identifier,
    pub arguments: Vec<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyAccessExpression {
    pub object: Box<Expression>,
    pub property: Identifier,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrayAccessExpression {
    pub array: Box<Expression>,
    pub index: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrayLiteral {
    pub elements: Vec<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssociativeArrayLiteral {
    pub pairs: Vec<KeyValuePair>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyValuePair {
    pub key: Expression,
    pub value: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnonymousFunction {
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeHint>,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncAnonymousFunction {
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeHint>,
    pub body: BlockStatement,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewExpression {
    pub class: Identifier,
    pub arguments: Vec<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TernaryExpression {
    pub condition: Box<Expression>,
    pub then_branch: Option<Box<Expression>>,
    pub else_branch: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NullCoalescingExpression {
    pub left: Box<Expression>,
    pub right: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceOfExpression {
    pub object: Box<Expression>,
    pub class: Identifier,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CastExpression {
    pub type_hint: TypeHint,
    pub value: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchExpression {
    pub subject: Box<Expression>,
    pub arms: Vec<MatchArm>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchArm {
    pub pattern: MatchPattern,
    pub body: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MatchPattern {
    Literal(Literal),
    Identifier(Identifier),
    Default,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrowFunction {
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeHint>,
    pub body: Box<Expression>,
    pub span: Span,
}

/// Type hints for Phoenix language
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TypeHint {
    Int,
    Float,
    String,
    Bool,
    Array,
    Object,
    Callable,
    Iterable,
    Void,
    Null,
    Mixed,
    Named(Identifier),
    Nullable(Box<TypeHint>),
    Union(Vec<TypeHint>),
}
