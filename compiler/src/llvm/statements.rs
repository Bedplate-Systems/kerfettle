use super::{Builder, Result, Type};
use crate::frontend::ast::{Expr, Stmt};
impl Builder<'_> {
    pub(super) fn label(&mut self, n: &str) {
        self.code.push(format!("{n}:"))
    }
    pub(super) fn jump(&mut self, n: &str) {
        self.code.push(format!("br label %{n}"))
    }
    fn condition(&mut self, e: &Expr, a: &str, b: &str) -> Result<()> {
        let v = self.typed(e, Type::Bool)?;
        self.code.push(format!("br i1 {v}, label %{a}, label %{b}"));
        Ok(())
    }
    pub(super) fn block(&mut self, body: &[Stmt]) -> Result<bool> {
        let outer = self.locals.clone();
        let mut done = false;
        for s in body {
            if done {
                return Err("unreachable statement".into());
            }
            match s {
                Stmt::Bind(n, m, e) => {
                    let v = self.expr(e)?;
                    self.bind(n, *m, v)?
                }
                Stmt::Set(n, e) => {
                    let l = self.local(n)?;
                    if matches!(l.ty, Type::Slice { .. }) {
                        return Err("slice parameter cannot be rebound".into());
                    }
                    if !l.mutable {
                        return Err(format!("immutable binding {n}").into());
                    }
                    let v = self.typed(e, l.ty)?;
                    let t = l.ty;
                    self.code
                        .push(format!("store {} {v}, ptr {}", t.ir(), l.ptr))
                }
                Stmt::SetIndex(n, index, e) => {
                    let local = self.local(n)?;
                    if !local.mutable {
                        return Err(format!("immutable binding {n}").into());
                    }
                    let (element, ptr) = self.element_ptr(n, &local, index)?;
                    let value = self.typed(e, element)?;
                    self.code
                        .push(format!("store {} {value}, ptr {ptr}", element.ir()));
                }
                Stmt::Return(e) => {
                    let v = self.typed(e, self.result)?;
                    let t = self.result;
                    self.code.push(format!("ret {} {v}", t.ir()));
                    done = true
                }
                Stmt::If(c, a, b) => {
                    let yes = self.id("yes");
                    let no = self.id("no");
                    let end = self.id("end");
                    self.condition(c, &yes, &no)?;
                    self.label(&yes);
                    let left = self.block(a)?;
                    if !left {
                        self.jump(&end)
                    }
                    self.label(&no);
                    let right = self.block(b)?;
                    if !right {
                        self.jump(&end)
                    }
                    done = left && right;
                    if !done {
                        self.label(&end)
                    }
                }
                Stmt::For(index, buffers, body) => self.for_buffers(index, buffers, body)?,
                Stmt::While(c, b) => {
                    let head = self.id("head");
                    let body = self.id("body");
                    let end = self.id("end");
                    self.jump(&head);
                    self.label(&head);
                    self.condition(c, &body, &end)?;
                    self.label(&body);
                    if !self.block(b)? {
                        self.jump(&head)
                    }
                    self.label(&end)
                }
            }
        }
        self.locals = outer;
        Ok(done)
    }
}
