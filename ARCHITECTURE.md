# Compiler architecture

The compiler package builds a Rust library and the kerfettle CLI. The library takes a source string and returns LLVM IR plus entry-point information. It can be exercised without a filesystem or a native toolchain.

| Component | Responsibility |
| --- | --- |
| [Library entry](compiler/src/lib.rs) | Coordinate parsing, signature collection and IR generation. |
| [Lexer](compiler/src/frontend/lexer.rs) | Recognize tokens and retain byte offsets. |
| [Parser](compiler/src/frontend/parser.rs) | Parse declarations, blocks and expressions with operator precedence. |
| [AST](compiler/src/frontend/ast.rs) | Represent functions, statements and expressions. |
| [Types](compiler/src/types.rs) | Represent scalars and aggregates. The [struct table](compiler/src/types/records.rs) owns nominal identities and field definitions. |
| [Signature checks](compiler/src/sema.rs) | Collect callable signatures and validate type equality and entry-point rules. |
| [LLVM backend](compiler/src/llvm/mod.rs) | Build functions, allocate local storage and assemble IR. |
| [Expressions](compiler/src/llvm/expressions.rs) | Check operands and lower arithmetic, calls and homogeneous array literals. |
| [Scalar conversions](compiler/src/llvm/conversions.rs) | Lower explicit numeric conversions and guard float-to-integer range. |
| [Checked integer operations](compiler/src/llvm/integers.rs) | Lower division, remainder and shifts with their trap and overflow rules. |
| [Buffer loops](compiler/src/llvm/loops.rs) | Lower while and bounded buffer loops. Track the nearest jump targets and the restricted index proof. |
| [Struct lowering](compiler/src/llvm/records.rs) | Emit LLVM aggregate definitions, constructors and field access. |
| [Statements](compiler/src/llvm/statements.rs) | Track lexical scope and mutability, lower branches and loops, enforce return paths. |
| [CLI](compiler/src/driver/mod.rs) | Dispatch commands, select outputs and propagate child exit status. |
| [Native toolchain](compiler/src/driver/native.rs) | Invoke Clang to compile an object and link an executable. |
| [Temporary files](compiler/src/driver/temp.rs) | Create and clean up per-invocation working directories. |

[Compiler tests](compiler/tests/frontend.rs) call the library. Source fixtures and native C callers live under [tests](tests). The [end-to-end harness](tools/verify.py) exercises the installed CLI interface, native traps and C interoperability.

The backend checks expression and statement semantics during lowering. LLVM IR is the sole lower-level representation. The [backend decision](docs/adr/0001-native.md) records the reasons for this choice.
