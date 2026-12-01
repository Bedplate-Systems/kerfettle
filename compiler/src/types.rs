#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Int,
    Bool,
    Float,
    Array(usize),
    Slice { element: Element, writable: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    I32,
    F64,
}

impl Element {
    pub fn scalar(self) -> Type {
        match self {
            Self::I32 => Type::Int,
            Self::F64 => Type::Float,
        }
    }
}
