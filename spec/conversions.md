# Scalar annotations and numeric conversions

Available in Kerfettle 0.1.13.

Use `let name: type = expression;` or `var name: type = expression;` to specify a local scalar type. The type can be `i32`, `bool`, `f64`, or [`i64`](i64.md) starting in 0.1.14. The initializer is required and must already have the declared type. Without an annotation, the initializer determines the type. Array bindings continue to infer their type from the initializer.

Use `f64(value)` to convert a signed `i32` to an exact `f64`. Use `i32(value)` to convert an `f64` to an `i32` by truncating toward zero. NaN, infinity and values whose truncated result falls outside the signed 32-bit range trap. For example, `i32(-2_147_483_648.75)` is `-2_147_483_648`, and `i32(2_147_483_648.0)` traps. The accepted binary64 values are strictly between `-2_147_483_649.0` and `2_147_483_648.0`. Lowering checks this range before emitting [LLVM's signed conversion](https://llvm.org/docs/LangRef.html#fptosi-to-instruction).

Kerfettle 0.1.14 adds [conversions involving i64](i64.md).

A conversion to the operand's own numeric type leaves the value unchanged. The operand is evaluated once. Conversions involving booleans, arrays or slices are type errors. An annotation never introduces an implicit conversion.
