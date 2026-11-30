fn sum(n: i32) -> i32 {
    var i = 0;
    var total = 0;
    while i < n {
        i = i + 1;
        total = total + i;
    }
    return total;
}

fn main() -> i32 {
    if sum(9) == 45 { return 0; }
    return 1;
}
