# Bitwise operators and shifts

Available for i32 in Kerfettle 0.1.11. See [i64](i64.md) for 64-bit operations.

Use `&`, `|`, and `^` for bitwise AND, OR, and exclusive OR on two `i32` operands. Prefix `~` complements all 32 bits of an `i32`. The inputs and results use their two's-complement bit patterns. Binary bitwise operators evaluate both operands from left to right.

`value << count` shifts left, fills the low bits with zero and discards bits beyond the high end. `value >> count` shifts right and fills the high bits with copies of the original sign bit. For example, `-7 >> 1` is `-4`. Both operands are `i32`. The count must be between 0 and 31 inclusive. A count outside this range traps when evaluated.

From weakest to strongest, the binary operators are `||`, `&&`, equality, ordered comparison, `|`, `^`, `&`, shifts, addition and subtraction, then multiplication, division and remainder. Binary operators of equal precedence associate left to right. Prefix operators bind more tightly. Thus `flags & mask != 0` means `(flags & mask) != 0`.
