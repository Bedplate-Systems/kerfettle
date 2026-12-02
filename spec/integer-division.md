# Signed integer division and numeric negation

Available for i32 in Kerfettle 0.1.10. See [i64](i64.md) for 64-bit operations.

For `i32` operands, `a / b` returns the signed quotient rounded toward zero. `a % b` returns the remainder. A nonzero remainder has the sign of `a`. For example, `-7 / 3` is `-2` and `-7 % 3` is `-1`. Both operators trap on a zero divisor when evaluated.

The one quotient that exceeds the `i32` range, `-2147483648 / -1`, wraps to `-2147483648`. Its remainder is zero. The compiler handles these cases before applying LLVM signed division or remainder. See the [LLVM instruction reference](https://llvm.org/docs/LangRef.html#sdiv-instruction).

Prefix `-` accepts `i32` and `f64`. It binds as tightly as `!` and more tightly than binary operators. Repeated prefix operators associate right to left. Negating the minimum `i32` wraps to itself. The decimal magnitude `2147483648` is accepted only as the immediate operand of prefix minus, forming the minimum integer literal. Negating `f64` changes the sign, including for zero.

Multiplication, division and remainder have equal precedence and associate left to right. Floating-point division follows [the binary64 rules](floating-point.md). Remainder requires `i32` on both sides.
