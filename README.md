# Kerfettle

Kerfettle 0.1.16 adds [named structs](spec/structs.md) with value semantics, field access and internal function calls.

Kerfettle 0.1.15 adds [local i64 and f64 arrays](spec/local-arrays.md) and [borrowed i64 slices](spec/slices.md).

Kerfettle 0.1.14 adds [signed 64-bit integers](spec/i64.md).

Kerfettle 0.1.13 adds [scalar annotations and explicit numeric conversions](spec/conversions.md).

Kerfettle 0.1.12 adds [hexadecimal and binary literals and digit separators](spec/numeric-literals.md).

Kerfettle 0.1.11 adds [bitwise operators and checked shifts](spec/bitwise.md).

Kerfettle 0.1.10 adds [signed integer division, remainder and numeric negation](spec/integer-division.md).

Kerfettle 0.1.9 adds [loop control and short-circuit boolean operators](spec/control-flow.md).

The [bounded buffer loop](spec/buffer-loops.md) visits valid indices across multiple arrays or slices.

The [batch distance example](tests/integration/batch-distance.kft) writes one result per coordinate pair directly into a caller-owned buffer.

Native C and C++ applications can pass buffers directly to a [borrowed slice](spec/slices.md). A [C++ caller](tests/integration/distance.cpp) passes two coordinate buffers to the [squared distance kernel](tests/integration/distance.kft). Its inputs must have equal lengths. See the [complete reduction example](examples/borrowed-input.kft).

An experimental native systems language from Bedplate Systems. The Rust front end and Clang CPU backend compile single-file programs with scalar functions and [bounds-checked local arrays](spec/local-arrays.md) to host machine code.

Read the [Kerfettle guide](https://bedplate-systems.github.io/kerfettle-docs/) for installation, language basics, the CLI and C/C++ integration. The [MDX source](https://github.com/Bedplate-Systems/kerfettle-docs) is maintained separately from the language specification.

## Example

The [language tour](examples/language-tour.kft) collects the implemented types, operators, control flow, structs and buffer syntax in one runnable file. Run `cargo run -- test examples/language-tour.kft`.

Open `.kft` files in VS Code with the [Kerfettle extension](https://github.com/Bedplate-Systems/kerfettle-vscode#readme) for highlighting, navigation and offline compiler diagnostics.

```text
fn main() -> i32 {
    let samples = [4, 9, 2, 6];
    var i = 0;
    var total = 0;
    while i < samples.len {
        total = total + samples[i];
        i = i + 1;
    }
    if total == 21 { return 0; }
    return 1;
}
```

## Arithmetic benchmark · Windows x64

Five timed runs of the same 32-bit recurrence per compiler. Each run starts at 17 and makes 20,000 calls of 100,003 steps. All outputs passed an independent modular-arithmetic reference. Lower elapsed times indicate shorter runs.

| Compiler | Median, ms | Range, ms | Compile, ms¹ | Object, bytes | Executable, bytes |
|---|---:|---:|---:|---:|---:|
| Kerfettle | 237 | 237–239 | 105.0 | 494 | 142,848 |
| C | 243 | 239–248 | 68.4 | 494 | 142,848 |
| C++ | 243 | 239–299 | 88.9 | 494 | 142,848 |
| Rust | 248 | 243–262 | 151.3 | 498 | 142,848 |
| Zig | 256 | 244–296 | 160.9 | 1,580 | 142,848 |

¹ One kernel-to-object compilation, excluding linking. All executables include the same C timing harness. Host: AMD64 Family 25 Model 80 Stepping 0, AuthenticAMD, 12 logical CPUs. Toolchains: Kerfettle 0.1.3, Clang 20.1.8 (also the Kerfettle backend), Rust 1.97.1 and Zig 0.14.1. The JSON records optimization flags and all five samples. The optimizer may simplify the recurrence; these results cover this workload on this host.

[Browse raw measurements](https://github.com/Bedplate-Systems/kerfettle-benchmarks/blob/beea6ff604f3715d9eca7ca32bebda01a79b511a/results/windows-x64.json).

## Build and test

Build with a stable Rust toolchain, Clang with opaque-pointer LLVM IR support, and a host C linker. On Windows x64 use a Visual Studio Developer PowerShell with the C++ workload and Windows SDK. Set KERFETTLE_CLANG to a specific clang executable when it is outside PATH.

    cargo build --locked
    cargo run -- check examples/sum.kft
    cargo run -- emit-ir examples/sum.kft
    cargo run -- run examples/sum.kft
    cargo run -- test examples/sum.kft tests/conformance/scalars.kft
    cargo run -- build tests/integration/kernel.kft --object -o kernel.o
    cargo test --locked
    python tools/verify.py

[Core specification](spec/core.md) · [Roadmap](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [C ABI](ABI.md) · [Numerics](NUMERICS.md) · [Licensing and naming review](docs/project-review.md)

## License

[Apache License 2.0](LICENSE).
