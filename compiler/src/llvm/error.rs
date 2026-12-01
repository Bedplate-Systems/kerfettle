use std::ops::Range;

pub(super) type Result<T> = std::result::Result<T, LowerError>;

pub(super) struct LowerError {
    message: String,
    span: Option<Range<usize>>,
}

impl LowerError {
    pub(super) fn at(mut self, span: Range<usize>) -> Self {
        self.span.get_or_insert(span);
        self
    }

    pub(super) fn render(self, function: &str) -> String {
        let context = format!("in {function}: {}", self.message);
        match self.span {
            Some(span) => format!("bytes {}..{}: {context}", span.start, span.end),
            None => context,
        }
    }
}

impl From<String> for LowerError {
    fn from(message: String) -> Self {
        Self {
            message,
            span: None,
        }
    }
}

impl From<&str> for LowerError {
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}
