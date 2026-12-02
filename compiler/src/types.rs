#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Int,
    Int64,
    Bool,
    Float,
    Array(usize),
    Slice { element: Element, writable: bool },
}

impl Type {
    pub fn is_integer(self) -> bool {
        matches!(self, Self::Int | Self::Int64)
    }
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
