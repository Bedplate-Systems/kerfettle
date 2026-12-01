# Borrowed numeric inputs

A parameter declared `values: []i32` or `values: []f64` borrows contiguous initialized elements of its declared type for the duration of a call. Read an element with `values[i]` and the element count with `values.len`. A named local i32 array can supply an i32 slice. A slice parameter can be forwarded to another parameter of the same element type. The call borrows storage without copying elements. Slice parameters cannot be returned, rebound, written through, or stored in locals. Multiple inputs may share storage.

The host ABI expands each slice in place to two arguments: a pointer to const int32_t or const double and a signed int32_t element count. A length of zero permits a null pointer. Negative lengths, a null pointer with positive length, and out-of-range indices trap. Hosts must keep storage aligned, initialized, alive and free of concurrent writes throughout the call. The compiler cannot validate the extent of foreign allocations.
