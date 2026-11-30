# Local i32 arrays

For a local array named a, a.len evaluates to its fixed length as an i32. Length is known at compile time. Array literals must have at most 2147483647 elements.

An array literal has the grammar "[" expression {"," expression} "]". It evaluates its i32 elements from left to right and creates a fixed-size value. Its length is part of its type. Local binding and whole-value assignment copy all elements. Mutable local arrays allow element assignment with name[index] = expression;. The index is evaluated and checked before the new value. The right-hand side must be i32.

name[index] reads one i32. Indices must be i32 and satisfy 0 <= index < length. Every invalid access terminates the executing program through a trap. Unsigned bounds checking rejects both negative and oversized indices. Index checks precede address calculation. Arrays of different lengths are incompatible. Empty literals, nested arrays, comparisons of arrays and arrays at function boundaries are outside this revision.
