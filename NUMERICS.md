# Numerics

Integer addition, subtraction, multiplication and unary negation use 32-bit modular arithmetic. LLVM instructions for these operations carry no nsw or nuw promise. Integer ordering uses signed predicates. The [signed division rules](spec/integer-division.md) define rounding, remainder, overflow and trapping on zero. The [bitwise rules](spec/bitwise.md) specify sign extension and valid shift counts.

[Explicit conversions](spec/conversions.md) preserve i32 values when widening and trap when a truncated f64 falls outside i32 range.

The [binary64 extension](spec/floating-point.md) defines rounding, division, signed zeros and unordered comparisons. The generated IR uses ordinary floating-point instructions without fast-math flags.
