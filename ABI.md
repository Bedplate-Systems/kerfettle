# Host ABI

A function whose parameters and result are all i32 exports its exact identifier with the host C calling convention. Use int32_t in C and extern "C" in C++. Functions involving bool have internal linkage. The executable entry main takes zero arguments and returns i32. Link objects for the same host architecture. There is no runtime library. Hosts must provide valid signatures and avoid symbol collisions with their CRT.
