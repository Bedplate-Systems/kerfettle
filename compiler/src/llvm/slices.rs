use super::{Builder, Local, Result, Type};
use crate::frontend::ast::{Expr, ExprKind};

use crate::types::Element;

impl Local {
    pub(super) fn element_type(&self) -> Result<Element> {
        match self.ty {
            Type::Array(_) => Ok(Element::I32),
            Type::Slice { element, .. } => Ok(element),
            _ => Err("expected an array or slice".into()),
        }
    }

    pub(super) fn element_count(&self) -> Option<String> {
        match self.ty {
            Type::Array(n) => Some(n.to_string()),
            Type::Slice { .. } => self.length.clone(),
            _ => None,
        }
    }
}

impl Builder<'_> {
    pub(super) fn bind_slice(
        &mut self,
        name: &str,
        element: Element,
        writable: bool,
        ptr: String,
        len: String,
    ) -> Result<()> {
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
                ty: Type::Slice { element, writable },
                ptr,
                mutable: writable,
                length: Some(len),
            },
        );
        Ok(())
    }

    pub(super) fn slice_argument(
        &self,
        expr: &Expr,
        expected: Element,
        writable: bool,
    ) -> Result<[String; 2]> {
        let ExprKind::Name(name) = &expr.kind else {
            return Err("slice argument requires a named array or slice".into());
        };
        let local = self.local(name)?;
        let len = local
            .element_count()
            .ok_or("slice argument requires an array or slice")?;
        if local.element_type()? != expected {
            return Err(format!("expected slice element {expected:?}").into());
        }
        if writable && !local.mutable {
            return Err("writable slice requires a writable array or slice".into());
        }
        Ok([format!("ptr {}", local.ptr), format!("i32 {len}")])
    }
}
