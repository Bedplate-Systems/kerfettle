use super::{Builder, Result, Type, Value};
use crate::{
    frontend::ast::{Expr, ExprKind},
    sema::require,
    types::Element,
};
impl Builder<'_> {
    pub(super) fn expr(&mut self, e: &Expr) -> Result<Value> {
        self.expression_kind(&e.kind)
            .map_err(|error| error.at(e.span.clone()))
    }
    pub(super) fn typed(&mut self, e: &Expr, expected: Type) -> Result<String> {
        let (ty, value) = self.expr(e)?;
        if ty != expected {
            return Err(super::LowerError::from(format!(
                "expected {}, found {}",
                self.records.type_name(expected),
                self.records.type_name(ty)
            ))
            .at(e.span.clone()));
        }
        Ok(value)
    }
    fn short_circuit(&mut self, conjunction: bool, lhs: &Expr, rhs: &Expr) -> Result<Value> {
        let left = self.typed(lhs, Type::Bool)?;
        let left_label = self.current_label.clone();
        let right_entry = self.id("logical_rhs");
        let done = self.id("logical_end");
        let (yes, no) = if conjunction {
            (&right_entry, &done)
        } else {
            (&done, &right_entry)
        };
        self.code
            .push(format!("br i1 {left}, label %{yes}, label %{no}"));
        self.label(&right_entry);
        let right = self.typed(rhs, Type::Bool)?;
        let right_label = self.current_label.clone();
        self.jump(&done);
        self.label(&done);
        Ok(self.inst(
            Type::Bool,
            format!(
                "phi i1 [ {}, %{left_label} ], [ {right}, %{right_label} ]",
                !conjunction
            ),
        ))
    }

    fn array_literal(&mut self, values: &[Expr]) -> Result<Value> {
        i32::try_from(values.len()).map_err(|_| "array length exceeds i32")?;
        let (first, rest) = values
            .split_first()
            .ok_or("array literal requires an element")?;
        let (scalar, first_value) = self.expr(first)?;
        let element = Element::from_scalar(scalar).ok_or_else(|| {
            super::LowerError::from("array elements require i32, i64 or f64").at(first.span.clone())
        })?;
        let ty = Type::Array(values.len(), element);
        let array_ir = ty.ir();
        let scalar_ir = scalar.ir();
        let mut aggregate = self.inst(
            ty,
            format!("insertvalue {array_ir} poison, {scalar_ir} {first_value}, 0"),
        );
        for (index, item) in rest.iter().enumerate() {
            let item = self.typed(item, scalar)?;
            let previous = aggregate.1;
            let position = index + 1;
            aggregate = self.inst(
                ty,
                format!("insertvalue {array_ir} {previous}, {scalar_ir} {item}, {position}"),
            );
        }
        Ok(aggregate)
    }

    fn expression_kind(&mut self, kind: &ExprKind) -> Result<Value> {
        Ok(match kind {
            ExprKind::Not(e) => {
                let value = self.typed(e, Type::Bool)?;
                self.inst(Type::Bool, format!("xor i1 {value}, true"))
            }
            ExprKind::Complement(e) => {
                let (ty, value) = self.integer_operand(e)?;
                self.inst(ty, format!("xor {} {value}, -1", ty.ir()))
            }
            ExprKind::Cast(target, operand) => self.cast(*target, operand)?,
            ExprKind::Negate(e) => {
                let (ty, value) = self.expr(e)?;
                let instruction = match ty {
                    Type::Int | Type::Int64 => format!("sub {} 0, {value}", ty.ir()),
                    Type::Float => format!("fneg double {value}"),
                    _ => return Err("unary minus requires i32, i64 or f64".into()),
                };
                self.inst(ty, instruction)
            }
            ExprKind::Int(i) => (Type::Int, i.to_string()),
            ExprKind::Int64(i) => (Type::Int64, i.to_string()),
            ExprKind::Float(f) => (Type::Float, format!("0x{:016X}", f.to_bits())),
            ExprKind::Bool(b) => (Type::Bool, b.to_string()),
            ExprKind::Array(values) => self.array_literal(values)?,
            ExprKind::Index(n, index) => {
                let local = self.local(n)?;
                let (element, ptr) = self.element_ptr(n, &local, index)?;
                self.inst(element, format!("load {}, ptr {ptr}", element.ir()))
            }
            ExprKind::Property(n, name) => self.property(n, name)?,
            ExprKind::Name(n) => {
                let l = self.local(n)?;
                if matches!(l.ty, Type::Slice { .. }) {
                    return Err("borrowed slice may only be indexed, measured or passed to a slice parameter".into());
                }
                self.inst(l.ty, format!("load {}, ptr {}", l.ty.ir(), l.ptr))
            }
            ExprKind::Call(n, args) => {
                if let Some(id) = self.records.id(n) {
                    return self.construct(id, args);
                }
                let (params, ty) = self
                    .functions
                    .get(n)
                    .ok_or_else(|| format!("unknown function {n}"))?;
                if args.len() != params.len() {
                    return Err(format!("wrong argument count for {n}").into());
                }
                let mut values = vec![];
                for (a, p) in args.iter().zip(params) {
                    if let Type::Slice { element, writable } = p {
                        values.extend(
                            self.slice_argument(a, *element, *writable)
                                .map_err(|e| e.at(a.span.clone()))?,
                        );
                        continue;
                    }
                    let v = self.typed(a, *p)?;
                    values.push(format!("{} {v}", p.ir()))
                }
                self.inst(*ty, format!("call {} @{n}({})", ty.ir(), values.join(", ")))
            }
            ExprKind::Binary(op, a, b) if op == "&&" || op == "||" => {
                self.short_circuit(op == "&&", a, b)?
            }
            ExprKind::Binary(op, lhs, rhs) if matches!(op.as_str(), "<<" | ">>") => {
                let (ty, lhs) = self.integer_operand(lhs)?;
                let rhs = self.typed(rhs, ty)?;
                self.integer_shift(ty, op == ">>", &lhs, &rhs)
            }
            ExprKind::Binary(op, a, b) => {
                let (t, l) = self.expr(a)?;
                let (u, r) = self.expr(b)?;
                if matches!(t, Type::Record(_)) || matches!(u, Type::Record(_)) {
                    return Err("structs do not support binary operators".into());
                }
                require(t, u)?;
                if matches!(t, Type::Array(..)) {
                    return Err("array binary operation is undefined".into());
                }
                if !t.is_integer() && t != Type::Float && op != "==" && op != "!=" {
                    require(t, Type::Int)?
                }
                if t.is_integer() && matches!(op.as_str(), "/" | "%") {
                    return Ok(self.integer_division(t, op == "%", &l, &r));
                }
                let code = if t == Type::Float {
                    match op.as_str() {
                        "+" => "fadd",
                        "-" => "fsub",
                        "*" => "fmul",
                        "/" => "fdiv",
                        "%" => return Err("remainder requires i32 or i64 operands".into()),
                        "&" | "|" | "^" => {
                            return Err("bitwise operators require i32 or i64 operands".into())
                        }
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
                        "&" => "and",
                        "|" => "or",
                        "^" => "xor",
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
