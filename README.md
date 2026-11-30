# Swarf

An experimental native systems language from Bedplate Systems. The first implementation compiles a single scalar module to host machine code using Rust and Clang.

Build with a stable Rust toolchain, Clang with opaque-pointer LLVM IR support, and a host C linker. On Windows x64 use a Visual Studio Developer PowerShell with the C++ workload and Windows SDK. Set SWARF_CLANG to a specific clang executable when it is outside PATH.

    cargo build --locked
    cargo run -- check examples/sum.sw
    cargo run -- emit-ir examples/sum.sw
    cargo run -- run examples/sum.sw
    cargo run -- test examples/sum.sw tests/conformance/scalars.sw
    cargo run -- build tests/integration/kernel.sw --object -o kernel.o
    cargo test --locked
    python tools/verify.py

[Core specification](spec/core.md) · [Roadmap](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [C ABI](ABI.md) · [Numerics](NUMERICS.md) · [Licensing and naming review](docs/project-review.md)
