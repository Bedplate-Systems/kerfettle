# Borrowed i32 inputs

A parameter declared `values: []i32` borrows contiguous initialized i32 elements for the duration of a call. Read an element with `values[i]` and the element count with `values.len`. A named local i32 array or another slice parameter can be passed directly. The call borrows storage without copying elements. Slice parameters cannot be returned, rebound, written through, or stored in locals. Multiple inputs may share storage.

The host ABI expands each slice in place to two arguments: a pointer to const int32_t and a signed int32_t element count. A length of zero permits a null pointer. Negative lengths, a null pointer with positive length, and out-of-range indices trap. Hosts must keep storage aligned, initialized, alive and free of concurrent writes throughout the call. The compiler cannot validate the extent of foreign allocations.
