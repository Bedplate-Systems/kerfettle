# Implementation status

Named structs support scalar fields, copies, field assignment and by-value calls within a module. Native C code calls numeric wrappers. See [the layout and linkage decision](docs/adr/0002-struct-values.md).

Local arrays and borrowed slices support i32, i64 and f64 elements with checked i32 indices.

Signed i64 scalars support arithmetic, bit masks, checked shifts and conversions, and C ABI calls. Buffers retain i32 indices.

Locals accept scalar type annotations. Explicit conversions connect i32 and f64 with checked narrowing.

Hexadecimal and binary literals encode i32 bit patterns. Digit separators work in all integer bases and decimal f64 literals.

Bitwise operators and checked shifts now support i32 masks and flags. Native tests compare every valid shift count against a C bit-pattern reference.

Signed i32 division and remainder trap on zero and define the minimum-integer overflow case. Prefix minus supports i32 and f64.

Both loop forms support break and continue. Native tests cover nested loop targets, boolean precedence and skipped writes and traps.

Bounded buffer loops remove per-element checks for direct indexing of all listed buffers.

Implemented read-only i32 and f64 slices for zero-copy calls from C and C++. Writable slices let kernels fill caller-owned buffers. Native tests cover batched squared distances and aliased inputs.

Expression diagnostics now preserve source ranges through lowering. Prefix ! supports boolean negation.

Implemented: single-file scalar functions, calls and recursion, initialized locals, lexical blocks, booleans, i32, wrapping arithmetic, comparisons, branches, loops, textual LLVM, host objects and executables, C differential harness.

The first compute extension adds fixed-size local i32 arrays, value copies and checked element loads and stores. Four native failure cases exercise negative and upper-bound indices on reads and writes.

The compiler library, front end, LLVM backend, native driver and integration tests have distinct modules. See [the source map](ARCHITECTURE.md).

Fixed local arrays support reading their length with array.len.

Binary64 scalar functions now support arithmetic and strict comparisons in the default host floating-point environment.

Next: improve diagnostic spans, bound parser nesting and analyze host symbol collisions. Add more integer widths, extend borrowed inputs to additional element types and specify layout for aggregate exchange with C on each supported target. SIMD follows a tested scalar reference. GPU, WASM and MLIR are research directions.

Verification queue: seed a parser fuzz target with each compile-fail case, add generated type-correct expression trees and a wrapping interpreter oracle, and exercise the C host under ASan/UBSan on Linux. Record minimized failures as regression programs.
