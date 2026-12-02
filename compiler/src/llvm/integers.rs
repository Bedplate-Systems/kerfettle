use super::{Builder, LowerError, Result, Type, Value};
use crate::{frontend::ast::Expr, sema::require};

impl Builder<'_> {
    pub(super) fn integer_operand(&mut self, expr: &Expr) -> Result<Value> {
        let value = self.expr(expr)?;
        if !value.0.is_integer() {
            require(value.0, Type::Int)
                .map_err(|error| LowerError::from(error).at(expr.span.clone()))?;
        }
        Ok(value)
    }
    pub(super) fn integer_shift(&mut self, ty: Type, right: bool, lhs: &str, rhs: &str) -> Value {
        // Unsigned comparison rejects negative counts too.
        let width = if ty == Type::Int64 { 64 } else { 32 };
        let ir = ty.ir();
        let (_, valid) = self.inst(Type::Bool, format!("icmp ult {ir} {rhs}, {width}"));
        self.trap_unless(&valid, "shift");
        let instruction = if right { "ashr" } else { "shl" };
        self.inst(ty, format!("{instruction} {ir} {lhs}, {rhs}"))
    }

    pub(super) fn integer_division(
        &mut self,
        ty: Type,
        remainder: bool,
        lhs: &str,
        rhs: &str,
    ) -> Value {
        let ir = ty.ir();
        let (_, nonzero) = self.inst(Type::Bool, format!("icmp ne {ir} {rhs}, 0"));
        self.trap_unless(&nonzero, "division");

        // LLVM signed division and remainder cannot evaluate MIN with -1.
        // Divide by 1 for that divisor and select the wrapping language result.
        let (_, negative_one) = self.inst(Type::Bool, format!("icmp eq {ir} {rhs}, -1"));
        let (_, safe_divisor) =
            self.inst(ty, format!("select i1 {negative_one}, {ir} 1, {ir} {rhs}"));
        let op = if remainder { "srem" } else { "sdiv" };
        let (_, normal) = self.inst(ty, format!("{op} {ir} {lhs}, {safe_divisor}"));
        let special = if remainder {
            "0".into()
        } else {
            self.inst(ty, format!("sub {ir} 0, {lhs}")).1
        };
        self.inst(
            ty,
            format!("select i1 {negative_one}, {ir} {special}, {ir} {normal}"),
        )
    }
}
