# Kerfettle scalar core, revision 1

The [struct extension](structs.md) adds nominal value types with scalar fields in compiler 0.1.16.

Prefix `!` accepts a bool and returns its logical complement. It binds more tightly than binary operators and associates right to left.

The [i64 extension](i64.md) adds signed 64-bit scalars in compiler 0.1.14.

The [conversion extension](conversions.md) adds explicit numeric conversions and scalar annotations in compiler 0.1.13.

The [numeric literal extension](numeric-literals.md) adds hexadecimal and binary integers and digit separators in compiler 0.1.12.

The [bitwise extension](bitwise.md) adds i32 bit operations and checked shifts in compiler 0.1.11.

The [signed division extension](integer-division.md) adds i32 division, remainder and numeric negation in compiler 0.1.10.

The [control-flow extension](control-flow.md) adds loop jumps and short-circuit logical operators in compiler 0.1.9.

The [bounded buffer loop extension](buffer-loops.md) adds iteration over one or more arrays or slices.

The [local arrays extension](local-arrays.md) adds aggregate values and trapping index operations in compiler 0.1.1.
The [binary64 extension](floating-point.md) adds f64 parameters, results and arithmetic in compiler 0.1.2.

A UTF-8 file is one module. Outside line comments (// through newline), tokens are ASCII. Names match [A-Za-z_][A-Za-z0-9_]*. Whitespace separates tokens. Keywords are reserved. Decimal literals range from 0 to 2147483647.

    module = function+
    function = "fn" name "(" [name ":" type {"," name ":" type}] ")" "->" type block
    type = "i32" | "bool"
    block = "{" statement* "}"
    statement = ("let" | "var") name "=" expression ";"
              | name "=" expression ";" | "return" expression ";"
              | "while" expression block | "if" expression block ["else" block]

Atoms are literals, true, false, local names, parenthesized expressions and named calls with comma-separated arguments. Binary precedence from low to high is equality (== !=), ordered comparison (< <= > >=), addition/subtraction, multiplication. Operators associate left. Evaluate operands and arguments left to right. Integer arithmetic wraps modulo 2^32. Ordered comparisons use signed order. Equality requires identical types. Conditions require bool. There are no implicit conversions.

Parameters and let bindings are immutable. var permits reassignment. A binding is visible after its initializer through its enclosing block. Redeclaration of a visible name is rejected. Functions have module-wide scope and may recurse. Return types must match and every path must return. Statements after an unconditional return are errors. A loop may execute zero times.

Each activation owns initialized scalar locals. All arguments and results are values. There are no pointers, aliasing operations, heap allocation, unsafe blocks, exceptions, floating point, imports or user-expressible undefined operations in this subset. Stack exhaustion and host tool failures are possible. This is an experimental implementation without an audited memory-safety guarantee. The C boundary supports i32-only function signatures on host x64. The executable entry point is fn main() -> i32.
