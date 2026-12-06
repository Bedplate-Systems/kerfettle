fn compile(source: &str) -> kerfettle::Result<String> {
    kerfettle::compile(source).map(|module| module.ir)
}
#[test]
fn rejects_invalid_programs() {
    for (body, reason) in [
        ("let x = 1; x = 2; return x;", "immutable"),
        ("return false;", "expected Int"),
        ("let n: f64 = 3; return 0;", "expected Float, found Int"),
        ("var n: bool = 1; return 0;", "expected Bool, found Int"),
        ("let n: i32; return 0;", "expected ="),
        (
            "return i32(true);",
            "numeric conversion requires i32, i64 or f64",
        ),
        (
            "return i32([1]);",
            "numeric conversion requires i32, i64 or f64",
        ),
        ("if true { let x = 1; } return x;", "unknown variable"),
        ("while 1 {} return 0;", "expected Bool"),
        ("return 1; return 2;", "unreachable"),
        ("var x = 0;", "missing return"),
        ("return missing();", "unknown function"),
        ("return 2147483648;", "out of range"),
        (
            "return i32(9_223_372_036_854_775_808i64);",
            "integer out of range",
        ),
        (
            "return i32(0x1_0000_0000_0000_0000i64);",
            "integer out of range",
        ),
        ("let n: i64 = 7; return 0;", "expected Int64, found Int"),
        ("return i32(1i64 << 1);", "expected Int64, found Int"),
        ("let n = 1.0i64; return 0;", "invalid digit or suffix"),
        ("return 2_147_483_648;", "integer out of range"),
        ("return 0x1_0000_0000;", "integer out of range"),
        ("return 0x;", "expected hexadecimal digit"),
        ("return 0b_1;", "expected binary digit"),
        ("return 0b102;", "invalid digit or suffix"),
        ("return 0x1g;", "invalid digit or suffix"),
        ("return 1__2;", "between digits"),
        ("return 1_;", "between digits"),
        ("let n = 1_.0; return 0;", "between digits"),
        (
            "let n = 1._0; return 0;",
            "expected digit after decimal point",
        ),
        ("return 1 + ;", "expected identifier"),
        ("let a = [true]; return 0;", "array elements require"),
        ("let a = [1i64, 2]; return 0;", "expected Int64, found Int"),
        (
            "let a = [1.0, 2i64]; return 0;",
            "expected Float, found Int64",
        ),
        (
            "var a = [1i64]; a[0] = 2; return 0;",
            "expected Int64, found Int",
        ),
        ("var a = [1i64]; a = [2.0]; return 0;", "expected Array"),
        (
            "let a = [1.0]; return i32(a[0i64]);",
            "expected Int, found Int64",
        ),
        ("let a = [1]; a[0] = 2; return 0;", "immutable"),
        ("let a = [1]; return a[false];", "expected Int"),
        ("var a = [1]; a = [2,3]; return 0;", "expected Array"),
        ("return 3 == [3];", "expected Array"),
        ("let n = 3.0 % 2.0; return 0;", "remainder requires i32"),
        ("return -true;", "unary minus requires"),
        ("return ~true;", "expected Int"),
        (
            "let n = 1.0 | 2.0; return 0;",
            "bitwise operators require i32",
        ),
        ("let n = 2.0 << 1.0; return 0;", "expected Int"),
        ("return true >> false;", "expected Int"),
        ("return 1 << true;", "expected Int, found Bool"),
        ("return -2147483649;", "out of range"),
        ("let n = 1; return n.len;", "len requires a local array"),
        ("let n = 2.0 + 3; return 0;", "expected Int"),
        ("let n = 2.; return 0;", "expected digit"),
    ] {
        assert!(
            compile(&format!("fn main() -> i32 {{ {body} }}"))
                .unwrap_err()
                .contains(reason),
            "{body}"
        );
    }
}
#[test]
fn accepts_forward_calls() {
    assert!(compile("fn main()->i32{return f(3);} fn f(a:i32)->i32{return a*2;}").is_ok())
}
#[test]
fn lexer_handles_unicode_comments() {
    assert!(compile("// 安全\nfn main()->i32{return 0;}").is_ok());
    assert!(compile("π").is_err())
}
