use super::Parser;
use crate::{types::records::Record, Result};
use std::collections::HashSet;

impl Parser<'_> {
    pub(super) fn record(&mut self) -> Result<()> {
        self.need("struct")?;
        let offset = self.tokens[self.i].offset;
        let name = self.name()?;
        if name == "main" || self.records.id(&name).is_some() {
            return Err(format!("byte {offset}: unavailable struct name {name}"));
        }
        self.need("{")?;
        let mut fields = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let offset = self.tokens[self.i].offset;
            let field = self.name()?;
            if !seen.insert(field.clone()) {
                return Err(format!("byte {offset}: duplicate field {field} in {name}"));
            }
            self.need(":")?;
            let ty = self.scalar_ty()?;
            fields.push((field, ty));
            if self.eat("}") {
                break;
            }
            self.need(",")?;
            if self.eat("}") {
                break;
            }
        }
        self.records.define(Record { name, fields });
        Ok(())
    }
}
