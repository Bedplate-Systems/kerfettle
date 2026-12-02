use crate::Result;
pub(super) struct Token<'a> {
    pub(super) value: &'a str,
    pub(super) offset: usize,
}
pub(super) fn lex(src: &str) -> Result<Vec<Token<'_>>> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let start = i;
        let c = b[i];
        i += 1;
        if c.is_ascii_whitespace() {
            continue;
        }
        if src[start..].starts_with("//") {
            i = src[start..].find('\n').map_or(b.len(), |n| start + n);
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1
            }
        } else if c.is_ascii_digit() {
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1
            }
            if b.get(i) == Some(&b'.') {
                i += 1;
                if !b.get(i).is_some_and(u8::is_ascii_digit) {
                    return Err(format!("byte {i}: expected digit after decimal point"));
                }
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
        } else if ["->", "==", "!=", "<=", ">=", "&&", "||", "<<", ">>"]
            .iter()
            .any(|op| src[start..].starts_with(op))
        {
            i += 1
        } else if !b"{}[]().:,;+-*/%=!<>&|^~".contains(&c) {
            return Err(format!("byte {start}: unexpected character"));
        }
        out.push(Token {
            value: &src[start..i],
            offset: start,
        });
    }
    out.push(Token {
        value: "",
        offset: i,
    });
    Ok(out)
}
