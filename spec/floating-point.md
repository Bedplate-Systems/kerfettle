# Binary64 scalar arithmetic

The f64 type uses IEEE 754 binary64. A decimal literal has digits on both sides of one decimal point. The [numeric literal rules](numeric-literals.md) allow separators between digits. The compiler rounds it to the nearest representable binary64 value, ties to even. Out-of-range literals are diagnostics. Prefix minus changes the sign, including for signed zero. There are no implicit conversions between f64, bool and i32.

In the default host floating-point environment, +, -, *, / use binary64 operations and round after each operation. Division has multiplicative precedence. IEEE infinities, signed zeros and NaNs propagate according to the operation. Ordered comparisons and equality are false when either operand is NaN. Inequality is true for unordered operands. Positive and negative zero compare equal. NaN payload bits are unspecified. Fast math, reassociation and fused multiply-add contraction are disabled. The host must preserve the default rounding mode and gradual underflow. Floating-point status flags are outside the language interface.

Functions can receive and return a C double as f64 and borrow a buffer of doubles as []f64. Local array literals contain i32 elements. Remainder on f64 and mixed arithmetic are rejected.
