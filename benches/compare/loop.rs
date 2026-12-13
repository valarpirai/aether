// Arithmetic while-loop, 1M iterations — measures raw operator/loop speed.
use std::hint::black_box;

fn main() {
    let limit: i64 = black_box(1_000_000);
    let mut total: i64 = 0;
    let mut i: i64 = 0;
    while i < limit {
        total += (i * i) % 7;
        i += 1;
    }
    println!("{}", total);
}
