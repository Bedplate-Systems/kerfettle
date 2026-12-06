use super::Type;
use std::collections::HashMap;

pub(crate) struct Record {
    pub name: String,
    pub fields: Vec<(String, Type)>,
}

#[derive(Default)]
pub(crate) struct Records {
    names: HashMap<String, usize>,
    definitions: Vec<Record>,
}

impl Records {
    pub fn id(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied()
    }

    pub fn define(&mut self, record: Record) {
        self.names
            .insert(record.name.clone(), self.definitions.len());
        self.definitions.push(record);
    }

    pub fn get(&self, id: usize) -> &Record {
        &self.definitions[id]
    }

    pub fn iter(&self) -> impl Iterator<Item = &Record> {
        self.definitions.iter()
    }

    pub fn type_name(&self, ty: Type) -> String {
        match ty {
            Type::Record(id) => self.get(id).name.clone(),
            _ => format!("{ty:?}"),
        }
    }
}
