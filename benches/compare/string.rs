// Build, join and split 50k strings — measures string alloc/concat/split.
use std::hint::black_box;

fn main() {
    let n: usize = black_box(50_000);
    let mut items: Vec<String> = Vec::new();
    for i in 0..n {
        items.push(format!("item{}", i));
    }
    let joined = items.join(",");
    let parts: Vec<&str> = joined.split(',').collect();
    println!("{} {}", parts.len(), joined.len());
}
