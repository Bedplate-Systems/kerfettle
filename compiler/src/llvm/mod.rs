mod error;
use error::{LowerError, Result};
mod expressions;
mod statements;
use crate::{
    frontend::ast::{Expr, Function},
    sema::Signatures,
    types::Type,
};
use std::collections::HashMap;
impl Type {
    fn ir(self) -> String {
        match self {
            Self::Int => "i32".into(),
            Self::Bool => "i1".into(),
            Self::Float => "double".into(),
            Self::Array(len) => format!("[{len} x i32]"),
        }
    }
}
type Value = (Type, String);
#[derive(Clone)]
struct Local {
    ty: Type,
    ptr: String,
    mutable: bool,
}
struct Builder<'a> {
    functions: &'a Signatures,
    locals: HashMap<String, Local>,
    entry: Vec<String>,
    code: Vec<String>,
    next: usize,
    result: Type,
}
impl Builder<'_> {
    fn id(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}{}", self.next)
    }
    fn inst(&mut self, ty: Type, instruction: String) -> Value {
        let id = self.id("%v");
        self.code.push(format!("{id} = {instruction}"));
        (ty, id)
    }
    fn bind(&mut self, n: &str, mutable: bool, (ty, value): Value) -> Result<()> {
        if self.locals.contains_key(n) {
            return Err(format!("duplicate binding {n}").into());
        }
        let ptr = self.id("%p");
        let t = ty.ir();
        self.entry.push(format!("{ptr} = alloca {t}"));
        self.code.push(format!("store {t} {value}, ptr {ptr}"));
        self.locals.insert(n.into(), Local { ty, ptr, mutable });
        Ok(())
    }
    fn local(&self, n: &str) -> Result<Local> {
        self.locals
            .get(n)
            .cloned()
            .ok_or_else(|| format!("unknown variable {n}").into())
    }
    fn element_ptr(&mut self, local: &Local, index: &Expr) -> Result<String> {
        let Type::Array(len) = local.ty else {
            return Err("indexing requires an array".into());
        };
        let index = self.typed(index, Type::Int)?;
        let (_, valid) = self.inst(Type::Bool, format!("icmp ult i32 {index}, {len}"));
        let ok = self.id("index_ok");
        let fail = self.id("index_fail");
        self.code
            .push(format!("br i1 {valid}, label %{ok}, label %{fail}"));
        self.label(&fail);
        self.code.push("call void @llvm.trap()".into());
        self.code.push("unreachable".into());
        self.label(&ok);
        let ptr = self.id("%element");
        self.code.push(format!(
            "{ptr} = getelementptr {}, ptr {}, i32 0, i32 {index}",
            local.ty.ir(),
            local.ptr
        ));
        Ok(ptr)
    }
}
pub(crate) fn emit(fs: &[Function], signatures: &Signatures) -> crate::Result<String> {
    let mut out = String::from("declare void @llvm.trap()\n");
    for f in fs {
        let mut b = Builder {
            functions: signatures,
            locals: HashMap::new(),
            entry: vec![],
            code: vec![],
            next: 0,
            result: f.ty,
        };
        let mut args = vec![];
        for (i, (n, t)) in f.params.iter().enumerate() {
            let v = format!("%arg{i}");
            args.push(format!("{} {v}", t.ir()));
            b.bind(n, false, (*t, v)).map_err(|e| e.render(&f.name))?
        }
        if !b.block(&f.body).map_err(|e| e.render(&f.name))? {
            return Err(format!("missing return in {}", f.name));
        }
        let linkage = if f.ty != Type::Int || f.params.iter().any(|p| p.1 != Type::Int) {
            "internal "
        } else {
            ""
        };
        out += &format!(
            "define {linkage}{} @{}({}) {{\nentry:\n",
            f.ty.ir(),
            f.name,
            args.join(", ")
        );
        for line in b.entry.into_iter().chain(b.code) {
            out += &line;
            out.push('\n')
        }
        out += "}\n";
    }
    Ok(out)
}
