use super::{
    ast::{Expr, ExprKind, Function, LoopJump, Module, Stmt},
    lexer::{lex, Token},
};
use crate::{
    types::{records::Records, Element, Type},
    Result,
};
use std::borrow::Cow;

mod records;

fn without_separators(token: &str) -> Cow<'_, str> {
    if token.contains('_') {
        Cow::Owned(token.replace('_', ""))
    } else {
        Cow::Borrowed(token)
    }
}

fn radix_digits(token: &str) -> Option<(u32, &str)> {
    match token.as_bytes().get(..2)? {
        b"0x" | b"0X" => Some((16, &token[2..])),
        b"0b" | b"0B" => Some((2, &token[2..])),
        _ => None,
    }
}

const PREFIX_PRECEDENCE: u8 = 11;

pub fn parse(src: &str) -> Result<Module> {
    let mut p = Parser {
        tokens: lex(src)?,
        i: 0,
        records: Records::default(),
    };
    while p.peek() == "struct" {
        p.record()?;
    }
    let mut functions = Vec::new();
    while p.peek() != "" {
        functions.push(p.function()?)
    }
    if functions.is_empty() {
        return Err("expected a function".into());
    }
    Ok(Module {
        records: p.records,
        functions,
    })
}
struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    i: usize,
    records: Records,
}
impl<'a> Parser<'a> {
    fn previous_end(&self) -> usize {
        let token = &self.tokens[self.i - 1];
        token.offset + token.value.len()
    }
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
                "fn", "break", "continue", "for", "in", "let", "var", "return", "if", "else",
                "while", "true", "false", "i32", "i64", "bool", "f64", "struct",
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
        if let Some(id) = self.records.id(self.peek()) {
            self.i += 1;
            Ok(Type::Record(id))
        } else {
            self.scalar_ty()
        }
    }
    fn scalar_ty(&mut self) -> Result<Type> {
        if self.eat("i32") {
            Ok(Type::Int)
        } else if self.eat("i64") {
            Ok(Type::Int64)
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
                let ty = if self.eat("[") {
                    self.need("]")?;
                    let writable = self.eat("var");
                    let element = if self.eat("i32") {
                        Element::I32
                    } else if self.eat("i64") {
                        Element::I64
                    } else if self.eat("f64") {
                        Element::F64
                    } else {
                        return Err(self.err("i32, i64 or f64 slice element"));
                    };
                    Type::Slice { element, writable }
                } else {
                    self.ty()?
                };
                params.push((n, ty));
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
        if self.eat("for") {
            let index = self.name()?;
            self.need("in")?;
            let mut buffers = vec![self.name()?];
            while self.eat(",") {
                buffers.push(self.name()?);
            }
            return Ok(Stmt::For(index, buffers, self.block()?));
        }
        if self.eat("while") {
            return Ok(Stmt::While(self.expr(0)?, self.block()?));
        }
        let start = self.tokens[self.i].offset;
        let s = if self.eat("break") {
            Stmt::LoopJump(LoopJump::Break, start..self.previous_end())
        } else if self.eat("continue") {
            Stmt::LoopJump(LoopJump::Continue, start..self.previous_end())
        } else if self.eat("return") {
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
            if !bind && self.eat(".") {
                let field = self.name()?;
                let target = start..self.previous_end();
                self.need("=")?;
                let value = self.expr(0)?;
                self.need(";")?;
                return Ok(Stmt::SetField(name, field, target, value));
            }
            let annotation = if bind && self.eat(":") {
                Some(self.ty()?)
            } else {
                None
            };
            self.need("=")?;
            let value = self.expr(0)?;
            if bind {
                Stmt::Bind(name, mutable, annotation, value)
            } else {
                Stmt::Set(name, value)
            }
        };
        self.need(";")?;
        Ok(s)
    }
    fn expr(&mut self, min: u8) -> Result<Expr> {
        let start = self.tokens[self.i].offset;
        let token = self.peek();
        let kind = if self.eat("!") {
            ExprKind::Not(Box::new(self.expr(PREFIX_PRECEDENCE)?))
        } else if self.eat("~") {
            ExprKind::Complement(Box::new(self.expr(PREFIX_PRECEDENCE)?))
        } else if self.eat("-") {
            let next = self.peek();
            if next.strip_suffix("i64").is_some_and(|digits| {
                without_separators(digits).parse::<u64>() == Ok(i64::MIN.unsigned_abs())
            }) {
                self.i += 1;
                ExprKind::Int64(i64::MIN)
            } else if without_separators(next).parse::<u32>() == Ok(i32::MIN.unsigned_abs()) {
                self.i += 1;
                ExprKind::Int(i32::MIN)
            } else {
                ExprKind::Negate(Box::new(self.expr(PREFIX_PRECEDENCE)?))
            }
        } else if self.eat("(") {
            let e = self.expr(0)?;
            self.need(")")?;
            e.kind
        } else if self.eat("[") {
            let mut values = vec![self.expr(0)?];
            while self.eat(",") {
                values.push(self.expr(0)?);
            }
            self.need("]")?;
            ExprKind::Array(values)
        } else if matches!(token, "i32" | "i64" | "f64") {
            let target = self.ty()?;
            self.need("(")?;
            let operand = self.expr(0)?;
            self.need(")")?;
            ExprKind::Cast(target, Box::new(operand))
        } else if self.eat("true") {
            ExprKind::Bool(true)
        } else if self.eat("false") {
            ExprKind::Bool(false)
        } else if token.starts_with(|c: char| c.is_ascii_digit()) {
            self.i += 1;
            let end = self.previous_end();
            let integer_error = || format!("bytes {start}..{end}: integer out of range: {token}");
            if let Some(wide) = token.strip_suffix("i64") {
                let value = if let Some((radix, digits)) = radix_digits(wide) {
                    u64::from_str_radix(&without_separators(digits), radix)
                        .map(|bits| bits as i64)
                        .map_err(|_| integer_error())?
                } else {
                    without_separators(wide)
                        .parse()
                        .map_err(|_| integer_error())?
                };
                ExprKind::Int64(value)
            } else if let Some((radix, digits)) = radix_digits(token) {
                let bits = u32::from_str_radix(&without_separators(digits), radix)
                    .map_err(|_| integer_error())?;
                ExprKind::Int(bits as i32)
            } else if token.contains('.') {
                let value: f64 = without_separators(token).parse().map_err(|_| {
                    format!("bytes {start}..{end}: invalid decimal literal: {token}")
                })?;
                if !value.is_finite() {
                    return Err(format!(
                        "bytes {start}..{end}: decimal literal out of range: {token}"
                    ));
                }
                ExprKind::Float(value)
            } else {
                ExprKind::Int(
                    without_separators(token)
                        .parse()
                        .map_err(|_| integer_error())?,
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
                ExprKind::Call(n, args)
            } else if self.eat("[") {
                let index = self.expr(0)?;
                self.need("]")?;
                ExprKind::Index(n, Box::new(index))
            } else if self.eat(".") {
                ExprKind::Property(n, self.name()?)
            } else {
                ExprKind::Name(n)
            }
        };
        let mut left = Expr {
            span: start..self.previous_end(),
            kind,
        };
        loop {
            let op = self.peek();
            let level = match op {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | ">" | "<=" | ">=" => 4,
                "|" => 5,
                "^" => 6,
                "&" => 7,
                "<<" | ">>" => 8,
                "+" | "-" => 9,
                "*" | "/" | "%" => 10,
                _ => break,
            };
            if level < min {
                break;
            }
            self.i += 1;
            let right = self.expr(level + 1)?;
            left = Expr {
                span: start..right.span.end,
                kind: ExprKind::Binary(op.to_owned(), Box::new(left), Box::new(right)),
            };
        }
        Ok(left)
    }
}
