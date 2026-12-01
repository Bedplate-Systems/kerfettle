# Host ABI

Numeric signatures accept and return i32 (int32_t) or f64 (double). Read-only []i32 and []f64 parameters expand to two adjacent C arguments, a pointer to const elements and an int32_t element count. See [slice lifetime and bounds](spec/slices.md).

Exported functions use the exact source identifier and host C calling convention. Use extern "C" in C++. Functions involving bool have internal linkage. The executable entry main takes zero arguments and returns i32. Link objects for the same host architecture. There is no runtime library. Hosts must provide valid signatures and avoid symbol collisions with their CRT.
