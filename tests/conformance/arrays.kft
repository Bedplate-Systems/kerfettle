fn sample(i: i32) -> i32 {
    var values = [10, 20, 30];
    let copy = values;
    values[i] = copy[i] + 1;
    return values[i] - copy[i];
}
fn main() -> i32 {
    var i = 0;
    while i < 3 {
        if sample(i) != 1 { return 1; }
        i = i + 1;
    }
    return 0;
}
