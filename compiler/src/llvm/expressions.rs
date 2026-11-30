use super::{Builder, Type, Value};
use crate::{frontend::ast::Expr, sema::require, Result};
impl Builder<'_> {
    pub(super) fn expr(&mut self, e: &Expr) -> Result<Value> {
        Ok(match e {
            Expr::Int(i) => (Type::Int, i.to_string()),
            Expr::Float(f) => (Type::Float, format!("0x{:016X}", f.to_bits())),
            Expr::Bool(b) => (Type::Bool, b.to_string()),
            Expr::Array(values) => {
                i32::try_from(values.len()).map_err(|_| "array length exceeds i32")?;
                let ty = Type::Array(values.len());
                let mut aggregate = "poison".to_owned();
                for (i, element) in values.iter().enumerate() {
                    let (t, value) = self.expr(element)?;
                    require(t, Type::Int)?;
                    aggregate = self
                        .inst(
                            ty,
                            format!("insertvalue {} {aggregate}, i32 {value}, {i}", ty.ir()),
                        )
                        .1;
                }
                (ty, aggregate)
            }
            Expr::Index(n, index) => {
                let local = self.local(n)?;
                let ptr = self.element_ptr(&local, index)?;
                self.inst(Type::Int, format!("load i32, ptr {ptr}"))
            }
            Expr::Length(n) => {
                let Type::Array(len) = self.local(n)?.ty else {
                    return Err("len requires a local array".into());
                };
                (Type::Int, len.to_string())
            }
            Expr::Name(n) => {
                let l = self.local(n)?;
                self.inst(l.ty, format!("load {}, ptr {}", l.ty.ir(), l.ptr))
            }
            Expr::Call(n, args) => {
                let (params, ty) = self
                    .functions
                    .get(n)
                    .ok_or_else(|| format!("unknown function {n}"))?;
                if args.len() != params.len() {
                    return Err(format!("wrong argument count for {n}"));
                }
                let mut values = vec![];
                for (a, p) in args.iter().zip(params) {
                    let (t, v) = self.expr(a)?;
                    require(t, *p)?;
                    values.push(format!("{} {v}", t.ir()))
                }
                self.inst(*ty, format!("call {} @{n}({})", ty.ir(), values.join(", ")))
            }
            Expr::Binary(op, a, b) => {
                let (t, l) = self.expr(a)?;
                let (u, r) = self.expr(b)?;
                require(t, u)?;
                if matches!(t, Type::Array(_)) {
                    return Err("array binary operation is undefined".into());
                }
                if t != Type::Float && op != "==" && op != "!=" {
                    require(t, Type::Int)?
                }
                let code = if t == Type::Float {
                    match op.as_str() {
                        "+" => "fadd",
                        "-" => "fsub",
                        "*" => "fmul",
                        "/" => "fdiv",
                        "==" => "fcmp oeq",
                        "!=" => "fcmp une",
                        "<" => "fcmp olt",
                        "<=" => "fcmp ole",
                        ">" => "fcmp ogt",
                        ">=" => "fcmp oge",
                        _ => unreachable!(),
                    }
                } else {
                    match op.as_str() {
                        "+" => "add",
                        "-" => "sub",
                        "*" => "mul",
                        "/" => return Err("division requires f64 operands".into()),
                        "==" => "icmp eq",
                        "!=" => "icmp ne",
                        "<" => "icmp slt",
                        "<=" => "icmp sle",
                        ">" => "icmp sgt",
                        ">=" => "icmp sge",
                        _ => unreachable!(),
                    }
                };
                self.inst(
                    if code.starts_with("icmp") || code.starts_with("fcmp") {
                        Type::Bool
                    } else {
                        t
                    },
                    format!("{code} {} {l}, {r}", t.ir()),
                )
            }
        })
    }
}
