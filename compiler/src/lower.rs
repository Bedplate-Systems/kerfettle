use crate::syntax::*;
use std::collections::HashMap;
type Signatures = HashMap<String, (Vec<Type>, Type)>;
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
fn require(actual: Type, expected: Type) -> Result<()> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("expected {expected:?}, found {actual:?}"))
    }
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
            return Err(format!("duplicate binding {n}"));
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
            .ok_or_else(|| format!("unknown variable {n}"))
    }
    fn element_ptr(&mut self, local: &Local, index: &Expr) -> Result<String> {
        let Type::Array(len) = local.ty else {
            return Err("indexing requires an array".into());
        };
        let (ty, index) = self.expr(index)?;
        require(ty, Type::Int)?;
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
    fn expr(&mut self, e: &Expr) -> Result<Value> {
        Ok(match e {
            Expr::Int(i) => (Type::Int, i.to_string()),
            Expr::Float(f) => (Type::Float, format!("0x{:016X}", f.to_bits())),
            Expr::Bool(b) => (Type::Bool, b.to_string()),
            Expr::Array(values) => {
                i32::try_from(values.len()).map_err(|_| "array length exceeds i32")?;
                let ty = Type::Array(values.len());
                let mut aggregate = "poison".to_owned();
                for (i, element) in values.iter().enumerate() {
                    let (t, value) = self.expr(element)?;
                    require(t, Type::Int)?;
                    aggregate = self
                        .inst(
                            ty,
                            format!("insertvalue {} {aggregate}, i32 {value}, {i}", ty.ir()),
                        )
                        .1;
                }
                (ty, aggregate)
            }
            Expr::Index(n, index) => {
                let local = self.local(n)?;
                let ptr = self.element_ptr(&local, index)?;
                self.inst(Type::Int, format!("load i32, ptr {ptr}"))
            }
            Expr::Length(n) => {
                let Type::Array(len) = self.local(n)?.ty else {
                    return Err("len requires a local array".into());
                };
                (Type::Int, len.to_string())
            }
            Expr::Name(n) => {
                let l = self.local(n)?;
                self.inst(l.ty, format!("load {}, ptr {}", l.ty.ir(), l.ptr))
            }
            Expr::Call(n, args) => {
                let (params, ty) = self
                    .functions
                    .get(n)
                    .ok_or_else(|| format!("unknown function {n}"))?;
                if args.len() != params.len() {
                    return Err(format!("wrong argument count for {n}"));
                }
                let mut values = vec![];
                for (a, p) in args.iter().zip(params) {
                    let (t, v) = self.expr(a)?;
                    require(t, *p)?;
                    values.push(format!("{} {v}", t.ir()))
                }
                self.inst(*ty, format!("call {} @{n}({})", ty.ir(), values.join(", ")))
            }
            Expr::Binary(op, a, b) => {
                let (t, l) = self.expr(a)?;
                let (u, r) = self.expr(b)?;
                require(t, u)?;
                if matches!(t, Type::Array(_)) {
                    return Err("array binary operation is undefined".into());
                }
                if t != Type::Float && op != "==" && op != "!=" {
                    require(t, Type::Int)?
                }
                let code = if t == Type::Float {
                    match op.as_str() {
                        "+" => "fadd",
                        "-" => "fsub",
                        "*" => "fmul",
                        "/" => "fdiv",
                        "==" => "fcmp oeq",
                        "!=" => "fcmp une",
                        "<" => "fcmp olt",
                        "<=" => "fcmp ole",
                        ">" => "fcmp ogt",
                        ">=" => "fcmp oge",
                        _ => unreachable!(),
                    }
                } else {
                    match op.as_str() {
                        "+" => "add",
                        "-" => "sub",
                        "*" => "mul",
                        "/" => return Err("division requires f64 operands".into()),
                        "==" => "icmp eq",
                        "!=" => "icmp ne",
                        "<" => "icmp slt",
                        "<=" => "icmp sle",
                        ">" => "icmp sgt",
                        ">=" => "icmp sge",
                        _ => unreachable!(),
                    }
                };
                self.inst(
                    if code.starts_with("icmp") || code.starts_with("fcmp") {
                        Type::Bool
                    } else {
                        t
                    },
                    format!("{code} {} {l}, {r}", t.ir()),
                )
            }
        })
    }
    fn label(&mut self, n: &str) {
        self.code.push(format!("{n}:"))
    }
    fn jump(&mut self, n: &str) {
        self.code.push(format!("br label %{n}"))
    }
    fn condition(&mut self, e: &Expr, a: &str, b: &str) -> Result<()> {
        let (t, v) = self.expr(e)?;
        require(t, Type::Bool)?;
        self.code.push(format!("br i1 {v}, label %{a}, label %{b}"));
        Ok(())
    }
    fn block(&mut self, body: &[Stmt]) -> Result<bool> {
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
                    if !l.mutable {
                        return Err(format!("immutable binding {n}"));
                    }
                    let (t, v) = self.expr(e)?;
                    require(t, l.ty)?;
                    self.code
                        .push(format!("store {} {v}, ptr {}", t.ir(), l.ptr))
                }
                Stmt::SetIndex(n, index, e) => {
                    let local = self.local(n)?;
                    if !local.mutable {
                        return Err(format!("immutable binding {n}"));
                    }
                    let ptr = self.element_ptr(&local, index)?;
                    let (ty, value) = self.expr(e)?;
                    require(ty, Type::Int)?;
                    self.code.push(format!("store i32 {value}, ptr {ptr}"));
                }
                Stmt::Return(e) => {
                    let (t, v) = self.expr(e)?;
                    require(t, self.result)?;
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
pub fn module(fs: &[Function]) -> Result<String> {
    let mut signatures = Signatures::new();
    for f in fs {
        if f.name == "main" && (!f.params.is_empty() || f.ty != Type::Int) {
            return Err("main requires () -> i32".into());
        }
        if signatures
            .insert(
                f.name.clone(),
                (f.params.iter().map(|p| p.1).collect(), f.ty),
            )
            .is_some()
        {
            return Err(format!("duplicate function {}", f.name));
        }
    }
    let mut out = String::from("declare void @llvm.trap()\n");
    for f in fs {
        let mut b = Builder {
            functions: &signatures,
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
            b.bind(n, false, (*t, v))?
        }
        if !b
            .block(&f.body)
            .map_err(|e| format!("in {}: {e}", f.name))?
        {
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
