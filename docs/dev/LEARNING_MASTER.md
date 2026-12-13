---
layout: default
title: "Aether — Learning Path: Master"
---

[Home](../index.md) › Developer Docs › Learning Path: Master

# Learning Path: Master

This is the third of three guides. You know the pipeline from [Start](LEARNING_START.md) and the features and tools from [Progress](LEARNING_PROGRESS.md). Now you learn the runtime, then how to measure and improve a real interpreter.

## Stage 4: The runtime (weeks 5 and 6)

The runtime is everything that happens while the program runs, besides evaluating the tree.

| Topic | Read | The idea |
|-------|------|----------|
| Memory | [MEMORY_MANAGEMENT.md](MEMORY_MANAGEMENT.md), `tests/gc_test.rs`, `tests/closure_leak_test.rs` | Reference counting frees data at once. A cycle never frees. |
| Async I/O | [ASYNC_IO.md](ASYNC_IO.md), `src/interpreter/io_pool.rs` | Blocking work runs on worker threads. The result returns on a channel. |
| Event loop | [EVENT_LOOP.md](EVENT_LOOP.md), `src/interpreter/event_loop.rs` | One thread dispatches callbacks as results arrive. |
| Network | [TCP_UDP.md](TCP_UDP.md) | A poll loop watches many sockets from one thread. |
| Plugins | [FFI_PLUGIN_SYSTEM.md](FFI_PLUGIN_SYSTEM.md), `src/interpreter/plugin.rs` | A language calls native code through a fixed protocol. |

### Check your understanding

1. Run the leak checker on the stress example. On macOS:

   ```bash
   cargo build
   leaks --atExit -- ./target/debug/aether examples/gc_stress_test.ae
   ```

2. Explain why the answer is zero leaks.
3. Write a program that would leak. Say which two values must point at each other.

### Exercises

1. Read `tests/closure_leak_test.rs`. Add one more leak case of your own.
2. Follow [PLUGIN_GUIDE.md](../lang/PLUGIN_GUIDE.md). Write a plugin that exposes one function.

## Stage 5: Measure, find, fix, prove (ongoing)

Mastery is a loop. Measure the cost. Find the cause with a profiler. Fix it with the smallest change. Prove it with a test and a new measurement.

### Step 1: Measure

```bash
cargo build --release
python3 benches/compare/run.py
```

This times four programs in Aether, Python, Node, and Rust. Read [benches/compare/README.md](../../benches/compare/README.md) for the rules of a fair run. Pick the row where Aether is furthest behind.

The Criterion suite in `benches/interpreter_bench.rs` tracks Aether against itself.

### Step 2: Find the cause

Do not guess. Profile.

```bash
# macOS: sample a running process for 3 seconds
./target/release/aether slow.ae &
sample $! 3 -file profile.txt
```

Find "Sort by top of stack" in the output. The top entries are where the time goes. On Linux, use `perf`.

### Step 3: Fix and prove

Write a test that pins the current behaviour. It must pass before your change and after. Then make the change. Then measure again.

### Real examples

Each performance fix in the history follows this loop. List them:

```bash
git log --oneline --grep='^perf:'
```

Read the diff and the message of each. Three show the pattern well.

| Commit subject | What the profile showed | The fix |
|----------------|-------------------------|---------|
| share parent scope on calls | Calls spent their time in `malloc` and `free`. Each call copied every global. | Share the parent scope by reference count. Copy only on write. |
| make join a native builtin | `join` took four times longer when the input doubled. | Build the string in one pass in Rust. |
| cheaper variable assignment and lookup hashing | Hashing was about a fifth of a loop's time. | Hash once per assignment. Use a cheaper hasher for names. |

The first fix made `fib(24)` about thirty times faster. Its guard is `tests/call_scope_test.rs`. The third has `tests/environment_test.rs`.

## Study the design

Good engineers find the weak spots on purpose. Aether has real ones.

1. **Closures copy their scope.** A counter closure returns `1 1 1`, not `1 2 3`. Read `tests/call_scope_test.rs`. Design a fix. Count what it breaks.
2. **Variables are found by name.** Every read is a hash lookup. Design a pass that turns names into slot numbers before the program runs.
3. **Comments are lost.** The lexer drops them, so the formatter cannot keep them.
4. **Docs drift from code.** At the time of writing, `docs/lang/BUILTINS.md` says `len` works on dicts, and the code rejects them. Find a mismatch and fix the side that is wrong.

## Build something real

[BACKLOG.md](BACKLOG.md) lists planned work: variadic arguments, tuples, generators, a `Result` type, and a bytecode compiler.

Pick one. Take it from start to finish: test first, then code, example, docs, checker, and formatter. The post-feature checklist is in [DEVELOPMENT.md](DEVELOPMENT.md#post-feature-checklist).

A bytecode compiler is the largest item. It replaces the tree walk with a compiled form and a fast loop. Read *Crafting Interpreters*, part two, first.

## Compare and keep learning

- Read *Crafting Interpreters* beside this code. Note where Lox and Aether chose differently, and say why.
- Run the benchmarks against a language you know. Explain each gap in one sentence.
- Read another small language's source and repeat Stage 1 on it.

You have mastered the basics when you can add a feature, find a slowdown, and prove your fix without help.

---
[← Progress](LEARNING_PROGRESS.md) &nbsp;&nbsp; [Home →](../index.md)
