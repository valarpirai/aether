---
layout: default
title: "Aether — Learning Path: Progress"
---

[Home](../index.md) › Developer Docs › Learning Path: Progress

# Learning Path: Progress

This is the second of three guides. You have read the core pipeline in [Start](LEARNING_START.md). Now you learn how real features cross every stage, and what tools surround a language.

## Stage 2: Language features (weeks 2 and 3)

Each feature teaches one idea. Read the code, then the tests, then the example.

| Feature | Read | The idea |
|---------|------|----------|
| Functions and closures | `src/interpreter/evaluator/functions.rs` | A closure is a function plus the scope it captured. |
| Structs and methods | `src/interpreter/evaluator/members.rs`, [STRUCT.md](../lang/STRUCT.md) | A method call dispatches on the type of the value. |
| Errors | [ERROR_HANDLING.md](../lang/ERROR_HANDLING.md), `RuntimeError` in `environment.rs` | An error is a value that unwinds the stack. |
| `match` and enums | `examples/match_demo.ae`, `examples/enum_demo.ae` | Pattern matching is a parser feature plus a runtime check. |
| Destructuring | [DESTRUCTURING.md](../lang/DESTRUCTURING.md) | Sugar that the parser expands into simpler steps. |
| Modules | `src/interpreter/evaluator/modules.rs`, [MODULE_SYSTEM.md](../lang/MODULE_SYSTEM.md) | An import runs a file and keeps its scope. |
| Iterators | [ITERATORS.md](../lang/ITERATORS.md) | A protocol, not a type. `for` calls it. |
| Standard library | `stdlib/*.ae` | A language can host its own library. |

### Trace one feature end to end

Pick `match`. Find it in each place, in order.

1. The `Match` token in `src/lexer/token.rs`.
2. The `Stmt::Match` node in `src/parser/ast.rs`.
3. The parse function in `src/parser/parse.rs`.
4. The evaluator arm in `src/interpreter/evaluator/statements.rs`.
5. The checker arm in `src/checker.rs`.
6. The printer arm in `src/formatter.rs`.

Every new syntax follows this path. The compiler helps: a missing arm in an exhaustive `match` is a build error.

### Built-in or stdlib

Some functions are written in Rust. Others are written in Aether. The rule is in [DEVELOPMENT.md](DEVELOPMENT.md#feature-implementation-decision-tree).

A real case shows why it matters. `join` was first written in Aether. It added to a string in a loop, and every `+` copied the whole result. Joining 100,000 items took 1.5 seconds. It is now a Rust built-in and takes milliseconds.

Learn this: code that is simple in the language can still be too slow to live there.

### Exercises

1. Add a stdlib function. Follow `.claude/rules/add-stdlib.md`. Write the test first.
2. Add a built-in. Follow `.claude/rules/add-builtin.md`.
3. Add a method to arrays. Follow `.claude/rules/add-member.md`.

Run `cargo run -- check examples/<your_demo>.ae` after each one. The checker should report no false alarms.

## Stage 3: Tools around the language (week 4)

A language is more than an evaluator. Read the tools to see the same tree used four more ways.

| Tool | Read | What it does with the tree |
|------|------|----------------------------|
| Checker | `src/checker.rs` | Finds undefined variables without running code. |
| Formatter | `src/formatter.rs` | Prints the tree back as source text. |
| Test runner | `src/test_runner.rs`, `stdlib/testing.ae` | Runs test functions and reports results. |
| REPL | `src/repl.rs`, [REPL.md](../lang/REPL.md) | Reads, evaluates, and prints in a loop. |
| Debugger | [DEBUGGER.md](DEBUGGER.md) | Pauses the evaluator at a `debugger` statement. |

Try each from the command line:

```bash
cargo run -- check examples/fizzbuzz.ae
cargo run -- fmt examples/fizzbuzz.ae
cargo run -- examples/debugger_demo.ae
```

### Two lessons from the formatter

A formatter must print only what the parser accepts. Aether once printed `and` where the lexer reads only `&&`. Formatted files stopped parsing. The fix was two lines. The test that caught it formats the output a second time and checks nothing changed.

The lexer throws comments away before the parser runs. So the formatter cannot keep them. To fix that you must change the lexer and the tree. This is why many real languages keep comments as tokens.

### Exercises

1. Write a checker rule that warns about a variable that is assigned but never read.
2. Make the formatter keep `//` comments. Start by listing every file you must change.

## Next

Continue with [Learning Path: Master](LEARNING_MASTER.md).

---
[← Start](LEARNING_START.md) &nbsp;&nbsp; [Master →](LEARNING_MASTER.md)
