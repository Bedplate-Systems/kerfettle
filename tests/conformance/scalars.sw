fn flip(b: bool) -> bool { return b == false; }
fn product(n: i32) -> i32 {
    if n <= 1 { return 1; } else { return product(n - 1) * n; }
}
fn main() -> i32 {
    let overflow = 2147483647 + 1;
    if overflow >= 0 { return 1; }
    if flip(true) { return 2; }
    if product(5) != 120 { return 3; }
    if 3 + 2 * 4 != 11 { return 4; }
    return 0;
}
