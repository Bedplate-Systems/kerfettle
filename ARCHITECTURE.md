# Compiler architecture

syntax.rs lexes ASCII tokens with byte offsets and builds function, statement and expression trees using precedence climbing. lower.rs collects function signatures before visiting bodies. Each expression produces a checked scalar type and IR operand. Basic blocks implement branches, loops and returns. Local allocations are hoisted to entry. main.rs manages private temporary directories, invokes Clang at O2, links objects and propagates process failures.

The first version uses LLVM IR as its sole lower-level representation. The typed expression and block boundaries can later feed a separate MIR when another backend needs it. See [ADR 0001](docs/adr/0001-native.md).
