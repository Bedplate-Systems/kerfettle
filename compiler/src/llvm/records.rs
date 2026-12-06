use super::{Builder, Local, LowerError, Result, Type, Value};
use crate::{frontend::ast::Expr, types::records::Records};
use std::{fmt::Write, ops::Range};

pub(super) fn emit_types(records: &Records, out: &mut String) {
    for (id, record) in records.iter().enumerate() {
        let fields: Vec<_> = record.fields.iter().map(|(_, ty)| ty.ir()).collect();
        writeln!(
            out,
            "{} = type {{ {} }}",
            Type::Record(id).ir(),
            fields.join(", ")
        )
        .expect("writing to a String");
    }
}

impl Builder<'_> {
    pub(super) fn construct(&mut self, id: usize, args: &[Expr]) -> Result<Value> {
        let record = self.records.get(id);
        if args.len() != record.fields.len() {
            return Err(format!(
                "{} requires {} constructor arguments, found {}",
                record.name,
                record.fields.len(),
                args.len()
            )
            .into());
        }
        let ty = Type::Record(id);
        let ir = ty.ir();
        let mut aggregate = "poison".to_owned();
        for (index, (arg, (_, field_ty))) in args.iter().zip(&record.fields).enumerate() {
            let value = self.typed(arg, *field_ty)?;
            aggregate = self
                .inst(
                    ty,
                    format!(
                        "insertvalue {ir} {aggregate}, {} {value}, {index}",
                        field_ty.ir()
                    ),
                )
                .1;
        }
        Ok((ty, aggregate))
    }

    fn field_ptr(&mut self, local: &Local, field: &str) -> Result<Value> {
        let Type::Record(id) = local.ty else {
            return Err("field access requires a struct".into());
        };
        let record = self.records.get(id);
        let (index, (_, ty)) = record
            .fields
            .iter()
            .enumerate()
            .find(|(_, (name, _))| name == field)
            .ok_or_else(|| format!("struct {} has no field {field}", record.name))?;
        let ptr = self.id("%field");
        self.code.push(format!(
            "{ptr} = getelementptr inbounds {}, ptr {}, i32 0, i32 {index}",
            local.ty.ir(),
            local.ptr
        ));
        Ok((*ty, ptr))
    }

    pub(super) fn property(&mut self, binding: &str, field: &str) -> Result<Value> {
        let local = self.local(binding)?;
        if field == "len" && !matches!(local.ty, Type::Record(_)) {
            return Ok((
                Type::Int,
                local
                    .element_count()
                    .ok_or("len requires a local array or slice")?,
            ));
        }
        let (ty, ptr) = self.field_ptr(&local, field)?;
        Ok(self.inst(ty, format!("load {}, ptr {ptr}", ty.ir())))
    }

    pub(super) fn set_field(
        &mut self,
        binding: &str,
        field: &str,
        target: &Range<usize>,
        expr: &Expr,
    ) -> Result<()> {
        let local = self
            .local(binding)
            .map_err(|error| error.at(target.clone()))?;
        if !local.mutable {
            return Err(LowerError::from(format!("immutable binding {binding}")).at(target.clone()));
        }
        let (ty, ptr) = self
            .field_ptr(&local, field)
            .map_err(|error| error.at(target.clone()))?;
        let value = self.typed(expr, ty)?;
        self.code
            .push(format!("store {} {value}, ptr {ptr}", ty.ir()));
        Ok(())
    }
}
