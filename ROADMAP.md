# Implementation status

Implemented: single-file scalar functions, calls and recursion, initialized locals, lexical blocks, booleans, i32, wrapping arithmetic, comparisons, branches, loops, textual LLVM, host objects and executables, C differential harness.

Next: improve diagnostic spans, bound parser nesting and analyze host symbol collisions. Add more integer widths before array layout and bounds-checked slices. Specify floating-point and struct layout before code generation. SIMD follows a tested scalar reference. GPU, WASM and MLIR are research directions.

Verification queue: seed a parser fuzz target with each compile-fail case, add generated type-correct expression trees and a wrapping interpreter oracle, and exercise the C host under ASan/UBSan on Linux. Record minimized failures as regression programs.
