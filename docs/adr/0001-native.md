# 0001. Emit textual LLVM IR and invoke Clang

Accepted for the scalar prototype. A single Rust crate owns tokenization, parsing, semantic checks and lowering. A typed scalar instruction stream is serialized directly into LLVM basic blocks. Clang parses and optimizes each module, writes a host object, then invokes the platform linker for executables.

Text IR is inspectable and keeps the Rust build free from LLVM development libraries. llvm-sys would bind the C API and require a matching local LLVM installation. Inkwell would add typed wrappers over that binding. Revisit when verification cost or IR construction time becomes measurable. Keep target-specific driver commands outside the parser. Future MLIR, SPIR-V, PTX, AMDGPU and WebAssembly work needs its own execution model and conformance suite.

Reference: https://llvm.org/docs/LangRef.html
