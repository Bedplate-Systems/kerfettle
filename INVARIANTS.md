# Compiler invariants

Only initialized values enter the local environment. A nested block restores its outer binding map. Mutations address the same storage across branches. Each reachable block ends in one terminator. A loop test dominates its body. Entry-block allocations keep loop iterations from consuming additional stack slots. Type errors abort lowering before any IR reaches Clang.
