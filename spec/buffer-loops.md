# Bounded buffer loops

A loop written as `for i in a, b { ... }` visits the indices from zero up to the shortest listed buffer length, exclusive. Each source is the name of a local array or slice parameter. A single source is valid. Lengths are read before the loop. If any length is zero, the body runs zero times. See [loop control](control-flow.md) for early exit and skipping an iteration.

The loop index is a new immutable i32 binding visible only in the body. The compiler omits repeated index checks for direct uses such as `a[i]` and `b[i]` because the loop bound proves both accesses valid. Offset indices such as `a[i + 1]` and accesses to unlisted buffers retain their ordinary checks. Writable slices may overlap, and the language preserves the order of writes and reads.
