# Numeric literals

Kerfettle 0.1.12 supports decimal, hexadecimal and binary integer literals. Unsuffixed literals have type `i32`. Use the [i64 suffix](i64.md) for a 64-bit integer. Prefixes `0x` and `0X` introduce hexadecimal digits, including `a` through `f` in either case. Prefixes `0b` and `0B` introduce binary digits.

Decimal integers range from `0` to `2147483647`. Prefix minus forms the minimum decimal literal, `-2147483648`. A hexadecimal or binary literal denotes a 32-bit pattern from zero through `0xFFFF_FFFF`. The resulting `i32` uses that pattern's two's-complement interpretation. For example, `0x8000_0000` is the minimum `i32` and `0xFFFF_FFFF` is `-1`. Larger patterns are errors.

Use a single underscore between two digits of the same part of a literal. For example, `1_000`, `0xFF_00`, `0b1010_0101`, and `12_345.6_25` are valid. An underscore immediately next to a base prefix, decimal point, another underscore, or the end of the literal is an error.

A decimal point separates the integer and fractional digits of an `f64` literal. Both groups must contain at least one decimal digit. Removing separators leaves the value and rounding unchanged. See [binary64 rounding and arithmetic](floating-point.md).
