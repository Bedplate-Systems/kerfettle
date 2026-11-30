fn main() -> i32 {
    var count = 0;
    while count < 100000 {
        let next = count + 1;
        if next > count { count = next; } else { return 1; }
    }
    return 0;
}
