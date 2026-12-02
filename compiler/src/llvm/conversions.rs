use super::{Builder, LowerError, Result, Type, Value};
use crate::frontend::ast::Expr;

impl Builder<'_> {
    pub(super) fn cast(&mut self, target: Type, operand: &Expr) -> Result<Value> {
        let (source, value) = self.expr(operand)?;
        match (source, target) {
            (Type::Int, Type::Int) | (Type::Float, Type::Float) => Ok((target, value)),
            (Type::Int, Type::Float) => {
                Ok(self.inst(target, format!("sitofp i32 {value} to double")))
            }
            (Type::Float, Type::Int) => Ok(self.float_to_integer(&value)),
            _ => {
                Err(LowerError::from("numeric conversion requires i32 or f64")
                    .at(operand.span.clone()))
            }
        }
    }

    fn float_to_integer(&mut self, value: &str) -> Value {
        // Truncate toward zero. The open bounds allow fractions just below i32::MIN.
        // Ordered comparisons reject NaN, and the interval excludes infinities.
        let lower = (i32::MIN as f64 - 1.0).to_bits();
        let upper = (i32::MAX as f64 + 1.0).to_bits();
        let (_, above) = self.inst(
            Type::Bool,
            format!("fcmp ogt double {value}, 0x{lower:016X}"),
        );
        let (_, below) = self.inst(
            Type::Bool,
            format!("fcmp olt double {value}, 0x{upper:016X}"),
        );
        let (_, valid) = self.inst(Type::Bool, format!("and i1 {above}, {below}"));
        self.trap_unless(&valid, "conversion");
        self.inst(Type::Int, format!("fptosi double {value} to i32"))
    }
}
