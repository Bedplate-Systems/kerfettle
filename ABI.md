# Host ABI

Numeric signatures accept and return i32 (int32_t), i64 (int64_t), or f64 (double). Slice parameters expand to two adjacent C arguments, an element pointer and an int32_t element count. Use a pointer to const for []i32, []i64 and []f64 and a writable pointer for []var i32, []var i64 and []var f64. See [slice lifetime and bounds](spec/slices.md).

Exported functions use the exact source identifier and host C calling convention. Use extern "C" in C++. Functions taking or returning bool or a struct have internal linkage. Translate between application structs and scalar or slice arguments in a wrapper. The [linked C wrapper test](tests/integration/struct-wrapper.c) calls a [Kerfettle function with internal struct values](tests/integration/struct-wrapper.kft).

The executable entry main takes zero arguments and returns i32. Link objects for the same host architecture. There is no runtime library. Hosts must provide valid signatures and avoid symbol collisions with their CRT.
