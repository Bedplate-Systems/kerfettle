use super::{Builder, LowerError, Result, Type, Value};
use crate::frontend::ast::Expr;

impl Builder<'_> {
    pub(super) fn cast(&mut self, target: Type, operand: &Expr) -> Result<Value> {
        let (source, value) = self.expr(operand)?;
        let result = match (source, target) {
            (Type::Int | Type::Int64 | Type::Float, _) if source == target => (target, value),
            (Type::Int | Type::Int64, Type::Float) => {
                self.inst(target, format!("sitofp {} {value} to double", source.ir()))
            }
            (Type::Int, Type::Int64) => self.inst(target, format!("sext i32 {value} to i64")),
            (Type::Int64, Type::Int) => {
                let (_, above) =
                    self.inst(Type::Bool, format!("icmp sge i64 {value}, {}", i32::MIN));
                let (_, below) =
                    self.inst(Type::Bool, format!("icmp sle i64 {value}, {}", i32::MAX));
                self.require_conversion_range(&above, &below);
                self.inst(target, format!("trunc i64 {value} to i32"))
            }
            (Type::Float, Type::Int | Type::Int64) => self.float_to_integer(target, &value),
            _ => {
                return Err(
                    LowerError::from("numeric conversion requires i32, i64 or f64")
                        .at(operand.span.clone()),
                );
            }
        };
        Ok(result)
    }

    fn require_conversion_range(&mut self, above: &str, below: &str) {
        let (_, valid) = self.inst(Type::Bool, format!("and i1 {above}, {below}"));
        self.trap_unless(&valid, "conversion");
    }

    fn float_to_integer(&mut self, target: Type, value: &str) -> Value {
        // At the i64 lower bound, binary64 spacing exceeds one. There is no
        // representable fraction below i64::MIN that truncates into range.
        let (predicate, lower, upper) = if target == Type::Int64 {
            ("oge", i64::MIN as f64, -(i64::MIN as f64))
        } else {
            ("ogt", i32::MIN as f64 - 1.0, i32::MAX as f64 + 1.0)
        };
        // Ordered comparisons reject NaN. The bounds also exclude infinities.
        let lower = lower.to_bits();
        let upper = upper.to_bits();
        let (_, above) = self.inst(
            Type::Bool,
            format!("fcmp {predicate} double {value}, 0x{lower:016X}"),
        );
        let (_, below) = self.inst(
            Type::Bool,
            format!("fcmp olt double {value}, 0x{upper:016X}"),
        );
        self.require_conversion_range(&above, &below);
        self.inst(target, format!("fptosi double {value} to {}", target.ir()))
    }
}
