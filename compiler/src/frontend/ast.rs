use crate::types::{records::Records, Type};
pub struct Module {
    pub records: Records,
    pub functions: Vec<Function>,
}
pub struct Function {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub ty: Type,
    pub body: Vec<Stmt>,
}
pub struct Expr {
    pub span: std::ops::Range<usize>,
    pub kind: ExprKind,
}
pub enum ExprKind {
    Not(Box<Expr>),
    Negate(Box<Expr>),
    Cast(Type, Box<Expr>),
    Complement(Box<Expr>),
    Int(i32),
    Int64(i64),
    Float(f64),
    Bool(bool),
    Name(String),
    Array(Vec<Expr>),
    Index(String, Box<Expr>),
    Property(String, String),
    Call(String, Vec<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
}
pub enum Stmt {
    Bind(String, bool, Option<Type>, Expr),
    Set(String, Expr),
    SetIndex(String, Expr, Expr),
    SetField(String, String, std::ops::Range<usize>, Expr),
    Return(Expr),
    LoopJump(LoopJump, std::ops::Range<usize>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    For(String, Vec<String>, Vec<Stmt>),
}

pub enum LoopJump {
    Break,
    Continue,
}
