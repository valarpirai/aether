// 200k string-keyed dict updates over 1000 keys — measures dict lookup/insert.
use std::collections::HashMap;
use std::hint::black_box;

fn main() {
    let n: usize = black_box(200_000);
    let mut counts: HashMap<String, i64> = HashMap::new();
    for i in 0..n {
        let key = format!("k{}", i % 1000);
        *counts.entry(key).or_insert(0) += 1;
    }
    let total: i64 = counts.values().sum();
    println!("{} {}", counts.len(), total);
}
