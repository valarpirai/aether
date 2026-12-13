---
layout: default
title: "Aether — Learning Path: Start"
---

[Home](../index.md) › Developer Docs › Learning Path: Start

# Learning Path: Start

This is the first of three guides for learning how to build a programming language by reading Aether.

It tells you what to read first, in what order, and how to check that you understood it.

| Guide | What it covers |
|-------|----------------|
| **Start** (this page) | Set up, then read the core pipeline: lexer, parser, evaluator |
| [Progress](LEARNING_PROGRESS.md) | Language features, then the tools around a language |
| [Master](LEARNING_MASTER.md) | Memory, concurrency, then measuring and improving a real interpreter |

## Why Aether works for learning

Aether is small and complete. The core pipeline you read in Stage 1 is about 5,000 lines. You can read all of it in a week.

It has real features: closures, structs, enums, `match`, modules, async I/O, and a plugin system. It has tests for each one.

## Before you start

You need three things.

1. One programming language you know well.
2. Comfort with recursion. A parser is a set of functions that call each other.
3. Basic data structures: hash maps, enums, trees.

Rust helps but you can learn it as you read. Look up each unfamiliar construct when you meet it.

*Crafting Interpreters* by Robert Nystrom is free online. It builds a language like Aether in two forms. Read its first part beside this guide.

## Set up

```bash
git clone https://github.com/valarpirai/aether.git
cd aether
cargo build
cargo run -- examples/hello.ae
```

Run tests with `cargo test -- --test-threads=1`. Always use one test thread.

## Stage 0: Orient (one hour)

The goal is to know what the language does before you read how.

1. Read [EXAMPLES.md](../lang/EXAMPLES.md).
2. Read and run `examples/hello.ae`, `examples/fizzbuzz.ae`, and `examples/recursion_demo.ae`.
3. Read [ARCHITECTURE.md](ARCHITECTURE.md). Focus on the pipeline and the module layout.

You are ready when you can say it in one breath: source text becomes tokens, tokens become a tree, and the evaluator walks the tree.

## Stage 1: The core pipeline (first week)

The goal is to understand the three stages every interpreter has. Read the files in this order.

| # | File | Lines | What to notice |
|---|------|-------|----------------|
| 1 | `src/lexer/token.rs` | 122 | Tokens are the vocabulary of the language. |
| 2 | `src/lexer/scanner.rs` | 476 | One loop. One `match` on each character. |
| 3 | `src/parser/ast.rs` | 841 | `Expr` produces a value. `Stmt` performs an action. |
| 4 | `src/parser/parse.rs` | 1,390 | One function per grammar rule. Precedence is the order of calls. |
| 5 | `src/interpreter/value.rs` | 620 | What a value is at runtime. |
| 6 | `src/interpreter/environment.rs` | 355 | Variables are a chain of maps. Each scope points to its parent. |
| 7 | `src/interpreter/evaluator/expressions.rs`, `operators.rs` | 700 | Walk the tree. Return a value. |
| 8 | `src/interpreter/evaluator/statements.rs` | 477 | `ControlFlow` carries `return`, `break`, and `continue` up the stack. |

Read the tests beside each file. They are the shortest specification.

- Lexer: `src/lexer/lexer_tests.rs`
- Parser: `src/parser/parser_tests.rs`
- Evaluator: `src/interpreter/interpreter_tests.rs`

Component docs go deeper: [LEXER.md](LEXER.md), [PARSER.md](PARSER.md), [INTERPRETER.md](INTERPRETER.md).

## Check your understanding

Take the line `let x = 1 + 2 * 3`.

1. Write the tokens.
2. Draw the tree. Find the matching shape in `parser_tests.rs`.
3. List the order in which the evaluator visits each node.
4. Say where `x` is stored and when.

Then find where the parser decides that `*` binds tighter than `+`. Point to the exact function.

## First exercise

Add an `unless` statement. `unless (cond) { body }` runs the body when the condition is false.

This touches every stage: token, lexer, AST node, parser, evaluator, checker, and formatter. The rule file `.claude/rules/add-syntax.md` lists each step in order.

Write the test first. Follow `.claude/rules/write-tests.md`.

## Next

Continue with [Learning Path: Progress](LEARNING_PROGRESS.md).

---
[← Home](../index.md) &nbsp;&nbsp; [Progress →](LEARNING_PROGRESS.md)
