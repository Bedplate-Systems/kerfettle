# Numerics

Integer addition, subtraction and multiplication use 32-bit modular arithmetic. LLVM instructions carry no nsw or nuw promise. Integer ordering uses signed predicates. Express negative values with subtraction. Integer division, saturating arithmetic and SIMD remain outside the implemented core.

The [binary64 extension](spec/floating-point.md) defines rounding, division, signed zeros and unordered comparisons. The generated IR uses ordinary floating-point instructions without fast-math flags.
