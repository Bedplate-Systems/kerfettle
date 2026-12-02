# Loop control and short-circuit operators

Available in Kerfettle 0.1.9.

## Control the current loop

Use `break;` to leave the nearest enclosing `while` or `for`. Use `continue;` to skip the rest of the current iteration. A `while` reevaluates its condition after `continue;`. A bounded `for` advances its index before checking whether another iteration exists.

Both statements require an enclosing loop within the current function. They transfer control unconditionally. A statement that follows an unconditional transfer in the same block is unreachable. A loop can run zero times, so it does not by itself satisfy a function's return requirement.

## Evaluate a condition only when needed

Both operands of `&&` and `||` must have type `bool`. Evaluate the left operand first. A false left operand makes `&&` return false without evaluating the right operand. A true left operand makes `||` return true without evaluating the right operand. In the other cases, evaluate the right operand and return its value.

Both operands are checked at compile time. Calls, writes and traps on the right occur only when that operand is evaluated. For example, `i < values.len && values[i] == target` skips the indexed access when `i` is at or beyond the upper bound. Use `i >= 0 && i < values.len` if negative indices are possible.

From weakest to strongest, the binary operators are `||`, `&&`, equality, ordered comparisons, addition and subtraction, then multiplication, division and remainder. Operators of the same precedence associate to the left. Prefix `!` and `-` bind more tightly than all binary operators.
