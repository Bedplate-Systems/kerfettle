use crate::{frontend::ast::Module, types::Type, Result};
use std::collections::HashMap;
pub(crate) type Signatures = HashMap<String, (Vec<Type>, Type)>;

pub(crate) fn require(actual: Type, expected: Type) -> Result<()> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("expected {expected:?}, found {actual:?}"))
    }
}

pub(crate) fn signatures(module: &Module) -> Result<Signatures> {
    let mut signatures = Signatures::new();
    for f in &module.functions {
        if module.records.id(&f.name).is_some() {
            return Err(format!("function {} conflicts with a struct", f.name));
        }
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
    Ok(signatures)
}
