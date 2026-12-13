# Cross-language benchmarks

This folder times the same four programs in Aether, Python, Node, and Rust.

## Run

```bash
cargo build --release
python3 benches/compare/run.py              # all benchmarks, 5 runs each
python3 benches/compare/run.py --runs 3 fib # one benchmark
```

The runner prints the median and minimum wall time per language. It also prints the time relative to Aether. A language that is not installed is skipped.

Rust programs are compiled with `rustc -O` into `target/compare/` before timing. The compile step is not timed. The Rust programs wrap their inputs in `black_box`, so the optimiser cannot fold the loops into constants.

## Benchmarks

| Name | What it measures |
|------|------------------|
| `fib` | Recursive `fib(24)`. Function-call overhead. |
| `loop` | A 1M-iteration `while` loop with integer arithmetic. |
| `dict` | 200k string-keyed dict updates over 1,000 keys. |
| `string` | Build, join, and split 50k strings. |

Each program prints one checksum line. The runner flags a mismatch between languages.

## Rules for fair results

- Use the release build. Debug builds are far slower.
- Wall time includes process start-up. Node and Python start in tens of milliseconds. Rust starts in a few, so its results on short programs are mostly start-up cost.
- Record the machine and the language versions when you share numbers.
- Keep the programs equivalent. Do not use a library call in one language that the others lack.

## Add a benchmark

1. Write `<name>.ae`, `<name>.py`, `<name>.js`, and `<name>.rs` with the same logic.
2. Print one checksum line from each.
3. Add `<name>` to `BENCHES` in `run.py`.

For Aether's own regression benchmarks, see `benches/interpreter_bench.rs`.
