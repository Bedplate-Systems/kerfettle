# Host ABI

Functions returning i32 can also export read-only []i32 inputs. Each slice becomes two adjacent C arguments, const int32_t * and int32_t length. See [slice lifetime and bounds](spec/slices.md).

A function whose parameters and result are all i32 exports its exact identifier with the host C calling convention. Use int32_t in C and extern "C" in C++. Functions involving bool have internal linkage. The executable entry main takes zero arguments and returns i32. Link objects for the same host architecture. There is no runtime library. Hosts must provide valid signatures and avoid symbol collisions with their CRT.
