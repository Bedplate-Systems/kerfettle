# Structs

Declare named structs before the first function in a module.

```kerfettle
struct Sample {
    count: i32,
    total: i64,
    scale: f64,
    valid: bool,
}

fn with_scale(sample: Sample, scale: f64) -> Sample {
    var changed = sample;
    changed.scale = scale;
    return changed;
}

fn main() -> i32 {
    let original = Sample(2, 5_000_000_000i64, 1.5, true);
    let changed = with_scale(original, 2.5);
    if changed.valid && original.scale == 1.5 && changed.scale == 2.5 {
        return 0;
    }
    return 1;
}
```

Each struct has at least one uniquely named field. A trailing comma is optional.
Fields may have type `i32`, `i64`, `f64`, or `bool`. Struct names are
unique within a source module and share the namespace with functions. The name
`main` is reserved for the executable entry function.

A constructor uses the struct name and one expression per field, in declaration
order. Expressions are evaluated once, from left to right, and their types must
match the corresponding fields exactly. Every field is initialized. Two different
structs have different types even if they declare the same fields.

Use `value.field` to read a field of a named binding. Use
`value.field = expression;` to write a field of a `var` binding. Bindings,
assignment, arguments and returns copy the whole value. Parameters have immutable
bindings. Struct values have no built-in arithmetic or comparisons. A struct
field can be called `len`. The built-in `len` property still reports array
and slice lengths.

The backend uses an unpacked LLVM aggregate with fields in declaration order.
The host target determines padding and alignment. The layout is implementation
detail for this milestone. Functions taking or returning structs have internal
linkage. C and C++ callers use a wrapper with the [existing host ABI](../ABI.md).

Nested structs, arrays and slices of structs, field access on temporary
expressions, and direct struct exchange with C are outside this milestone.
