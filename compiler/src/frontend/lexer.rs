use crate::Result;
pub(super) struct Token<'a> {
    pub(super) value: &'a str,
    pub(super) offset: usize,
}
fn digits(
    bytes: &[u8],
    mut at: usize,
    valid: impl Fn(u8) -> bool,
    expected: &str,
) -> Result<usize> {
    if !bytes.get(at).copied().is_some_and(&valid) {
        return Err(format!("byte {at}: {expected}"));
    }
    at += 1;
    while let Some(&next) = bytes.get(at) {
        if next == b'_' {
            if !bytes.get(at + 1).copied().is_some_and(&valid) {
                return Err(format!(
                    "byte {at}: digit separator must appear between digits"
                ));
            }
            at += 2;
        } else if valid(next) {
            at += 1;
        } else {
            break;
        }
    }
    Ok(at)
}

fn number_end(bytes: &[u8], start: usize) -> Result<usize> {
    let decimal = |c: u8| c.is_ascii_digit();
    let mut end = match bytes.get(start..start + 2) {
        Some(b"0x" | b"0X") => digits(
            bytes,
            start + 2,
            |c| c.is_ascii_hexdigit(),
            "expected hexadecimal digit",
        )?,
        Some(b"0b" | b"0B") => digits(
            bytes,
            start + 2,
            |c| matches!(c, b'0' | b'1'),
            "expected binary digit",
        )?,
        _ => {
            let mut end = digits(bytes, start, decimal, "expected decimal digit")?;
            if bytes.get(end) == Some(&b'.') {
                end = digits(
                    bytes,
                    end + 1,
                    decimal,
                    "expected digit after decimal point",
                )?;
            }
            end
        }
    };
    if !bytes[start..end].contains(&b'.') && bytes.get(end..end + 3) == Some(b"i64") {
        end += 3;
    }
    if bytes
        .get(end)
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
    {
        return Err(format!(
            "byte {end}: invalid digit or suffix in numeric literal"
        ));
    }
    Ok(end)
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
            i = number_end(b, start)?;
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
