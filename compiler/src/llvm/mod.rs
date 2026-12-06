mod conversions;
mod error;
use error::{LowerError, Result};
mod expressions;
mod integers;
mod loops;
mod records;
mod slices;
mod statements;
use crate::{
    frontend::ast::{Expr, Module},
    sema::Signatures,
    types::{records::Records, Type},
};
use std::collections::HashMap;
impl Type {
    fn ir(self) -> String {
        match self {
            Self::Int => "i32".into(),
            Self::Int64 => "i64".into(),
            Self::Bool => "i1".into(),
            Self::Float => "double".into(),
            Self::Record(id) => format!("%record.{id}"),
            Self::Array(len, element) => format!("[{len} x {}]", element.scalar().ir()),
            Self::Slice { .. } => "ptr".into(),
        }
    }
}
type Value = (Type, String);
#[derive(Clone)]
struct Local {
    ty: Type,
    ptr: String,
    mutable: bool,
    length: Option<String>,
}
struct Builder<'a> {
    functions: &'a Signatures,
    records: &'a Records,
    locals: HashMap<String, Local>,
    entry: Vec<String>,
    code: Vec<String>,
    loop_bounds: HashMap<String, Vec<String>>,
    loop_targets: Vec<loops::LoopTargets>,
    current_label: String,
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
        self.locals.insert(
            n.into(),
            Local {
                ty,
                ptr,
                mutable,
                length: None,
            },
        );
        Ok(())
    }
    fn local(&self, n: &str) -> Result<Local> {
        self.locals
            .get(n)
            .cloned()
            .ok_or_else(|| format!("unknown variable {n}").into())
    }
    fn element_ptr(&mut self, name: &str, local: &Local, index: &Expr) -> Result<Value> {
        let len = local
            .element_count()
            .ok_or("indexing requires an array or slice")?;
        let covered = match &index.kind {
            crate::frontend::ast::ExprKind::Name(binding) => self
                .loop_bounds
                .get(binding)
                .is_some_and(|buffers| buffers.iter().any(|buffer| buffer == name)),
            _ => false,
        };
        let index = self.typed(index, Type::Int)?;
        if !covered {
            self.check_index(&index, &len);
        }
        let element = local.element_type()?.scalar();
        let ptr = self.id("%element");
        self.code.push(format!(
            "{ptr} = getelementptr inbounds {}, ptr {}, i32 {index}",
            element.ir(),
            local.ptr
        ));
        Ok((element, ptr))
    }

    fn check_index(&mut self, index: &str, len: &str) {
        let (_, valid) = self.inst(Type::Bool, format!("icmp ult i32 {index}, {len}"));
        self.trap_unless(&valid, "index");
    }

    fn trap_unless(&mut self, valid: &str, operation: &str) {
        let ok = self.id(&format!("{operation}_ok"));
        let fail = self.id(&format!("{operation}_fail"));
        self.code
            .push(format!("br i1 {valid}, label %{ok}, label %{fail}"));
        self.label(&fail);
        self.code.push("call void @llvm.trap()".into());
        self.code.push("unreachable".into());
        self.label(&ok);
    }
}
pub(crate) fn emit(module: &Module, signatures: &Signatures) -> crate::Result<String> {
    let mut out = String::from("declare void @llvm.trap()\n");
    records::emit_types(&module.records, &mut out);
    for f in &module.functions {
        let mut b = Builder {
            functions: signatures,
            records: &module.records,
            locals: HashMap::new(),
            entry: vec![],
            code: vec![],
            loop_bounds: HashMap::new(),
            loop_targets: Vec::new(),
            current_label: "entry".into(),
            next: 0,
            result: f.ty,
        };
        let mut args = vec![];
        for (i, (n, t)) in f.params.iter().enumerate() {
            let v = format!("%arg{i}");
            if let Type::Slice { element, writable } = t {
                let len = format!("%len{i}");
                args.extend([format!("ptr {v}"), format!("i32 {len}")]);
                b.bind_slice(n, *element, *writable, v, len)
                    .map_err(|e| e.render(&f.name))?;
                continue;
            }
            args.push(format!("{} {v}", t.ir()));
            b.bind(n, false, (*t, v)).map_err(|e| e.render(&f.name))?
        }
        if !b.block(&f.body).map_err(|e| e.render(&f.name))? {
            return Err(format!("missing return in {}", f.name));
        }
        let linkage = if !matches!(f.ty, Type::Int | Type::Int64 | Type::Float)
            || f.params.iter().any(|p| {
                !matches!(
                    p.1,
                    Type::Int | Type::Int64 | Type::Float | Type::Slice { .. }
                )
            }) {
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
