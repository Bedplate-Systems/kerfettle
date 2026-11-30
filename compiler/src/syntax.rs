pub type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Int,
    Bool,
    Float,
    Array(usize),
}
impl Type {
    pub fn ir(self) -> String {
        match self {
            Self::Int => "i32".into(),
            Self::Bool => "i1".into(),
            Self::Float => "double".into(),
            Self::Array(len) => format!("[{len} x i32]"),
        }
    }
}
pub struct Function {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub ty: Type,
    pub body: Vec<Stmt>,
}
pub enum Expr {
    Int(i32),
    Float(f64),
    Bool(bool),
    Name(String),
    Array(Vec<Expr>),
    Index(String, Box<Expr>),
    Length(String),
    Call(String, Vec<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
}
pub enum Stmt {
    Bind(String, bool, Expr),
    Set(String, Expr),
    SetIndex(String, Expr, Expr),
    Return(Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
}
struct Token<'a> {
    value: &'a str,
    offset: usize,
}
fn lex(src: &str) -> Result<Vec<Token<'_>>> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let start = i;
        let c = b[i];
        i += 1;
        if c.is_ascii_whitespace() {
            continue;
        }
        if src[start..].starts_with("//") {
            i = src[start..].find('\n').map_or(b.len(), |n| start + n);
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1
            }
        } else if c.is_ascii_digit() {
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1
            }
            if b.get(i) == Some(&b'.') {
                i += 1;
                if !b.get(i).is_some_and(u8::is_ascii_digit) {
                    return Err(format!("byte {i}: expected digit after decimal point"));
                }
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
        } else if ["->", "==", "!=", "<=", ">="]
            .iter()
            .any(|op| src[start..].starts_with(op))
        {
            i += 1
        } else if !b"{}[]().:,;+-*/=<>".contains(&c) {
            return Err(format!("byte {start}: unexpected character"));
        }
        out.push(Token {
            value: &src[start..i],
            offset: start,
        });
    }
    out.push(Token {
        value: "",
        offset: i,
    });
    Ok(out)
}
pub fn parse(src: &str) -> Result<Vec<Function>> {
    let mut p = Parser {
        tokens: lex(src)?,
        i: 0,
    };
    let mut functions = Vec::new();
    while p.peek() != "" {
        functions.push(p.function()?)
    }
    if functions.is_empty() {
        return Err("expected a function".into());
    }
    Ok(functions)
}
struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    i: usize,
}
impl<'a> Parser<'a> {
    fn peek(&self) -> &'a str {
        self.tokens[self.i].value
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn err(&self, s: &str) -> String {
        format!(
            "byte {}: expected {}, found {:?}",
            self.tokens[self.i].offset,
            s,
            self.peek()
        )
    }
    fn need(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.err(s))
        }
    }
    fn name(&mut self) -> Result<String> {
        let s = self.peek();
        if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && ![
                "fn", "let", "var", "return", "if", "else", "while", "true", "false", "i32",
                "bool", "f64",
            ]
            .contains(&s)
        {
            self.i += 1;
            Ok(s.to_owned())
        } else {
            Err(self.err("identifier"))
        }
    }
    fn ty(&mut self) -> Result<Type> {
        if self.eat("i32") {
            Ok(Type::Int)
        } else if self.eat("bool") {
            Ok(Type::Bool)
        } else if self.eat("f64") {
            Ok(Type::Float)
        } else {
            Err(self.err("type"))
        }
    }
    fn function(&mut self) -> Result<Function> {
        self.need("fn")?;
        let name = self.name()?;
        self.need("(")?;
        let mut params = Vec::new();
        if !self.eat(")") {
            loop {
                let n = self.name()?;
                self.need(":")?;
                params.push((n, self.ty()?));
                if self.eat(")") {
                    break;
                }
                self.need(",")?
            }
        }
        self.need("->")?;
        Ok(Function {
            name,
            params,
            ty: self.ty()?,
            body: self.block()?,
        })
    }
    fn block(&mut self) -> Result<Vec<Stmt>> {
        self.need("{")?;
        let mut body = Vec::new();
        while !self.eat("}") {
            body.push(self.statement()?)
        }
        Ok(body)
    }
    fn statement(&mut self) -> Result<Stmt> {
        if self.eat("if") {
            let c = self.expr(0)?;
            let yes = self.block()?;
            let no = if self.eat("else") {
                self.block()?
            } else {
                vec![]
            };
            return Ok(Stmt::If(c, yes, no));
        }
        if self.eat("while") {
            return Ok(Stmt::While(self.expr(0)?, self.block()?));
        }
        let s = if self.eat("return") {
            Stmt::Return(self.expr(0)?)
        } else {
            let mutable = self.eat("var");
            let bind = mutable || self.eat("let");
            let name = self.name()?;
            if !bind && self.eat("[") {
                let index = self.expr(0)?;
                self.need("]")?;
                self.need("=")?;
                let value = self.expr(0)?;
                self.need(";")?;
                return Ok(Stmt::SetIndex(name, index, value));
            }
            self.need("=")?;
            let value = self.expr(0)?;
            if bind {
                Stmt::Bind(name, mutable, value)
            } else {
                Stmt::Set(name, value)
            }
        };
        self.need(";")?;
        Ok(s)
    }
    fn expr(&mut self, min: u8) -> Result<Expr> {
        let token = self.peek();
        let mut left = if self.eat("(") {
            let e = self.expr(0)?;
            self.need(")")?;
            e
        } else if self.eat("[") {
            let mut values = vec![self.expr(0)?];
            while self.eat(",") {
                values.push(self.expr(0)?);
            }
            self.need("]")?;
            Expr::Array(values)
        } else if self.eat("true") {
            Expr::Bool(true)
        } else if self.eat("false") {
            Expr::Bool(false)
        } else if token.starts_with(|c: char| c.is_ascii_digit()) {
            self.i += 1;
            if token.contains('.') {
                let value: f64 = token
                    .parse()
                    .map_err(|_| format!("invalid decimal literal: {token}"))?;
                if !value.is_finite() {
                    return Err(format!("decimal literal out of range: {token}"));
                }
                Expr::Float(value)
            } else {
                Expr::Int(
                    token
                        .parse()
                        .map_err(|_| format!("integer out of range: {token}"))?,
                )
            }
        } else {
            let n = self.name()?;
            if self.eat("(") {
                let mut args = Vec::new();
                if !self.eat(")") {
                    loop {
                        args.push(self.expr(0)?);
                        if self.eat(")") {
                            break;
                        }
                        self.need(",")?
                    }
                }
                Expr::Call(n, args)
            } else if self.eat("[") {
                let index = self.expr(0)?;
                self.need("]")?;
                Expr::Index(n, Box::new(index))
            } else if self.eat(".") {
                self.need("len")?;
                Expr::Length(n)
            } else {
                Expr::Name(n)
            }
        };
        loop {
            let op = self.peek();
            let level = match op {
                "==" | "!=" => 1,
                "<" | ">" | "<=" | ">=" => 2,
                "+" | "-" => 3,
                "*" | "/" => 4,
                _ => break,
            };
            if level < min {
                break;
            }
            self.i += 1;
            left = Expr::Binary(
                op.to_owned(),
                Box::new(left),
                Box::new(self.expr(level + 1)?),
            );
        }
        Ok(left)
    }
}
