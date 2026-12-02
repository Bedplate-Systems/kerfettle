use super::{Builder, Result, Type};
use crate::frontend::ast::{Expr, LoopJump, Stmt};

pub(super) struct LoopTargets {
    exit: String,
    resume: String,
}

impl Builder<'_> {
    pub(super) fn loop_jump(&mut self, jump: &LoopJump) -> Result<()> {
        let targets = self.loop_targets.last().ok_or(match jump {
            LoopJump::Break => "break requires an enclosing loop",
            LoopJump::Continue => "continue requires an enclosing loop",
        })?;
        let label = match jump {
            LoopJump::Break => &targets.exit,
            LoopJump::Continue => &targets.resume,
        };
        self.jump(&label.clone());
        Ok(())
    }

    fn loop_body(&mut self, body: &[Stmt], resume: &str, exit: &str) -> Result<()> {
        self.loop_targets.push(LoopTargets {
            exit: exit.into(),
            resume: resume.into(),
        });
        let result = self.block(body);
        self.loop_targets.pop();
        if !result? {
            self.jump(resume);
        }
        Ok(())
    }

    pub(super) fn while_loop(&mut self, condition: &Expr, body: &[Stmt]) -> Result<()> {
        let head = self.id("while_head");
        let body_label = self.id("while_body");
        let exit = self.id("while_end");
        self.jump(&head);
        self.label(&head);
        self.condition(condition, &body_label, &exit)?;
        self.label(&body_label);
        self.loop_body(body, &head, &exit)?;
        self.label(&exit);
        Ok(())
    }

    pub(super) fn for_buffers(
        &mut self,
        index: &str,
        buffers: &[String],
        body: &[Stmt],
    ) -> Result<()> {
        let mut lengths = buffers.iter().map(|name| {
            self.local(name)?
                .element_count()
                .ok_or_else(|| format!("for loop requires an array or slice: {name}").into())
        });
        let mut limit = lengths
            .next()
            .expect("parser requires at least one buffer")?;
        for len in lengths.collect::<Result<Vec<_>>>()? {
            let (_, shorter) = self.inst(Type::Bool, format!("icmp slt i32 {len}, {limit}"));
            (_, limit) = self.inst(
                Type::Int,
                format!("select i1 {shorter}, i32 {len}, i32 {limit}"),
            );
        }

        self.bind(index, false, (Type::Int, "0".into()))?;
        let ptr = self.local(index)?.ptr;
        self.loop_bounds.insert(index.into(), buffers.to_vec());
        let head = self.id("for_head");
        let body_label = self.id("for_body");
        let advance = self.id("for_advance");
        let end = self.id("for_end");
        self.jump(&head);
        self.label(&head);
        let (_, current) = self.inst(Type::Int, format!("load i32, ptr {ptr}"));
        let (_, more) = self.inst(Type::Bool, format!("icmp slt i32 {current}, {limit}"));
        self.code
            .push(format!("br i1 {more}, label %{body_label}, label %{end}"));
        self.label(&body_label);
        self.loop_body(body, &advance, &end)?;
        self.label(&advance);
        let (_, current) = self.inst(Type::Int, format!("load i32, ptr {ptr}"));
        let (_, next) = self.inst(Type::Int, format!("add nuw nsw i32 {current}, 1"));
        self.code.push(format!("store i32 {next}, ptr {ptr}"));
        self.jump(&head);
        self.label(&end);
        self.loop_bounds.remove(index);
        self.locals.remove(index);
        Ok(())
    }
}
