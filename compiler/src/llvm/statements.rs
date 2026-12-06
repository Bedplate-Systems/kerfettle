use super::{Builder, Result, Type};
use crate::frontend::ast::{Expr, Stmt};
impl Builder<'_> {
    pub(super) fn label(&mut self, n: &str) {
        self.current_label = n.to_owned();
        self.code.push(format!("{n}:"))
    }
    pub(super) fn jump(&mut self, n: &str) {
        self.code.push(format!("br label %{n}"))
    }
    pub(super) fn condition(&mut self, e: &Expr, a: &str, b: &str) -> Result<()> {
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
                Stmt::Bind(n, m, annotation, e) => {
                    let v = match annotation {
                        Some(ty) => (*ty, self.typed(e, *ty)?),
                        None => self.expr(e)?,
                    };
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
                Stmt::SetField(binding, field, target, expr) => {
                    self.set_field(binding, field, target, expr)?;
                }
                Stmt::LoopJump(jump, span) => {
                    self.loop_jump(jump)
                        .map_err(|error| error.at(span.clone()))?;
                    done = true;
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
                Stmt::While(condition, body) => self.while_loop(condition, body)?,
            }
        }
        self.locals = outer;
        Ok(done)
    }
}
