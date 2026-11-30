# Numerics

Addition, subtraction and multiplication use 32-bit modular arithmetic. LLVM instructions carry no nsw or nuw promise. Ordering uses signed predicates. Decimal literals are positive or zero. Express negative values with subtraction. Division, floating point, fast math, saturating arithmetic and SIMD are outside revision 1.
