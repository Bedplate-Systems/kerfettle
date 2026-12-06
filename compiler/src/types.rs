pub(crate) mod records;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Int,
    Int64,
    Bool,
    Float,
    Record(usize),
    Array(usize, Element),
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
    I64,
    F64,
}

impl Element {
    pub fn from_scalar(ty: Type) -> Option<Self> {
        match ty {
            Type::Int => Some(Self::I32),
            Type::Int64 => Some(Self::I64),
            Type::Float => Some(Self::F64),
            _ => None,
        }
    }

    pub fn scalar(self) -> Type {
        match self {
            Self::I32 => Type::Int,
            Self::I64 => Type::Int64,
            Self::F64 => Type::Float,
        }
    }
}
