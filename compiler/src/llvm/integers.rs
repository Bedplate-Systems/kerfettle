use super::{Builder, Type, Value};

impl Builder<'_> {
    pub(super) fn integer_division(&mut self, remainder: bool, lhs: &str, rhs: &str) -> Value {
        let (_, nonzero) = self.inst(Type::Bool, format!("icmp ne i32 {rhs}, 0"));
        self.trap_unless(&nonzero, "division");

        // LLVM signed division and remainder cannot evaluate MIN with -1.
        // Divide by 1 for that divisor and select the wrapping language result.
        let (_, negative_one) = self.inst(Type::Bool, format!("icmp eq i32 {rhs}, -1"));
        let (_, safe_divisor) = self.inst(
            Type::Int,
            format!("select i1 {negative_one}, i32 1, i32 {rhs}"),
        );
        let op = if remainder { "srem" } else { "sdiv" };
        let (_, normal) = self.inst(Type::Int, format!("{op} i32 {lhs}, {safe_divisor}"));
        let special = if remainder {
            "0".into()
        } else {
            self.inst(Type::Int, format!("sub i32 0, {lhs}")).1
        };
        self.inst(
            Type::Int,
            format!("select i1 {negative_one}, i32 {special}, i32 {normal}"),
        )
    }
}
