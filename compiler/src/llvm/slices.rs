use super::{Builder, Local, Result, Type};
use crate::frontend::ast::{Expr, ExprKind};

impl Local {
    pub(super) fn element_count(&self) -> Option<String> {
        match self.ty {
            Type::Array(n) => Some(n.to_string()),
            Type::Slice => self.length.clone(),
            _ => None,
        }
    }
}

impl Builder<'_> {
    pub(super) fn bind_slice(&mut self, name: &str, ptr: String, len: String) -> Result<()> {
        if self.locals.contains_key(name) {
            return Err(format!("duplicate binding {name}").into());
        }
        let (_, empty) = self.inst(Type::Bool, format!("icmp eq i32 {len}, 0"));
        let (_, positive) = self.inst(Type::Bool, format!("icmp sgt i32 {len}, 0"));
        let (_, present) = self.inst(Type::Bool, format!("icmp ne ptr {ptr}, null"));
        let (_, nonempty) = self.inst(Type::Bool, format!("and i1 {positive}, {present}"));
        let (_, valid) = self.inst(Type::Bool, format!("or i1 {empty}, {nonempty}"));
        let ok = self.id("slice_ok");
        let fail = self.id("slice_fail");
        self.code
            .push(format!("br i1 {valid}, label %{ok}, label %{fail}"));
        self.label(&fail);
        self.code
            .extend(["call void @llvm.trap()".into(), "unreachable".into()]);
        self.label(&ok);
        self.locals.insert(
            name.into(),
            Local {
                ty: Type::Slice,
                ptr,
                mutable: false,
                length: Some(len),
            },
        );
        Ok(())
    }

    pub(super) fn slice_argument(&self, expr: &Expr) -> Result<[String; 2]> {
        let ExprKind::Name(name) = &expr.kind else {
            return Err("slice argument requires a named array or slice".into());
        };
        let local = self.local(name)?;
        let len = local
            .element_count()
            .ok_or("slice argument requires an array or slice")?;
        Ok([format!("ptr {}", local.ptr), format!("i32 {len}")])
    }
}
