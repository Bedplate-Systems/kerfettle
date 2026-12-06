fn compile(source: &str) -> kerfettle::Result<String> {
    kerfettle::compile(source).map(|module| module.ir)
}

#[test]
fn struct_errors_cover_declarations_constructors_and_fields() {
    for (source, reason) in [
        (
            "struct A {} fn f() -> i32 { return 0; }",
            "expected identifier",
        ),
        ("struct A { x: i32, x: i64 }", "duplicate field x"),
        (
            "struct A { x: i32 } struct A { y: i32 }",
            "unavailable struct name A",
        ),
        ("struct main { x: i32 }", "unavailable struct name main"),
        (
            "struct A { x: i32 } fn A() -> i32 { return 0; }",
            "conflicts with a struct",
        ),
        ("struct A { x: i32 } struct B { x: A }", "expected type"),
        (
            "struct A { x: i32 } fn f() -> A { return A(); }",
            "requires 1 constructor arguments",
        ),
        (
            "struct A { x: i32 } fn f() -> A { return A(true); }",
            "expected Int, found Bool",
        ),
        (
            "struct A { x: i32 } struct B { x: i32 } fn f() -> A { return B(1); }",
            "expected A, found B",
        ),
        (
            "struct A { x: i32 } fn f(a: A) -> i32 { a.x = 2; return a.x; }",
            "immutable binding a",
        ),
        (
            "struct A { x: i32 } fn f() -> i32 { var a = A(1); a.y = 2; return a.x; }",
            "struct A has no field y",
        ),
        (
            "struct A { x: i32 } fn f() -> i32 { var a = A(1); a.x = 2i64; return a.x; }",
            "expected Int, found Int64",
        ),
        (
            "struct A { x: i32 } fn f(a: A) -> i32 { return a.y; }",
            "struct A has no field y",
        ),
        (
            "struct A { x: i32 } fn f() -> bool { return A(1) == A(1); }",
            "structs do not support binary operators",
        ),
    ] {
        let error = compile(source).unwrap_err();
        assert!(error.contains(reason), "{source}: {error}");
    }
}

#[test]
fn struct_argument_or_result_keeps_function_internal() {
    let source = "
        struct Sample { a: i32, b: i64, c: f64, d: bool }
        fn create(a: i32) -> Sample { return Sample(a, 2i64, 3.0, true); }
        fn extract(sample: Sample) -> i32 { return sample.a; }
        fn wrapper(a: i32) -> i32 { return extract(create(a)); }
    ";
    let ir = compile(source).expect("structs compile");
    for expected in [
        "%record.0 = type { i32, i64, double, i1 }",
        "define internal %record.0 @create",
        "define internal i32 @extract(%record.0",
        "define i32 @wrapper(i32",
        "getelementptr inbounds %record.0",
    ] {
        assert!(ir.contains(expected), "{expected} missing from {ir}");
    }
}
