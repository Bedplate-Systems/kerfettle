# ADR 0002 — Native struct values

Status: accepted.

The first struct implementation uses nominal types with fully initialized
scalar fields and by-value semantics. The parser accepts declarations before
functions, so it can resolve named types in signatures and local annotations.
The front end assigns module-local type IDs. The LLVM backend emits an
identified, unpacked aggregate per ID, with typed field accesses and aggregate
loads and stores. LLVM owns target alignment and optimization.

An exported C function keeps the existing scalar and slice ABI. Struct
parameters and results make a function internal. Matching field order alone
cannot specify portable aggregate arguments and returns because Windows and
Linux use different calling conventions. C interoperability tests call scalar
wrappers. Direct aggregate exchange requires a separate target-specific ABI
decision with native layout and calling-convention tests.
