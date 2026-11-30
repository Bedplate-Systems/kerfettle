fn roundtrip(x: f64, y: f64) -> f64 { return (x + y) - x; }

fn main() -> i32 {
    let zero = 0.0;
    let negative = zero - 1.0;
    let negative_zero = zero / negative;
    let infinity = 1.0 / zero;
    let nan = zero / zero;
    if nan == nan { return 1; }
    if nan < zero { return 2; }
    if nan != nan {
        if negative_zero != zero { return 3; }
        if 1.0 / negative_zero >= zero { return 4; }
        if infinity <= 10000000.0 { return 5; }
        if roundtrip(9007199254740992.0, 1.0) != zero { return 6; }
        if 1.0 + 2.0 * 8.0 / 4.0 != 5.0 { return 7; }
        return 0;
    }
    return 8;
}
