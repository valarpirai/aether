//! Tests for the native join(array, separator) builtin.

use aether_lang::interpreter::Evaluator;
use aether_lang::lexer::Scanner;
use aether_lang::parser::ast::Stmt;
use aether_lang::parser::Parser;
use std::time::{Duration, Instant};

/// Runs every statement but the last, then evaluates the last expression.
/// Uses the evaluator without stdlib, so `join` must be a builtin.
fn eval(source: &str) -> Result<String, String> {
    let tokens = Scanner::new(source)
        .scan_tokens()
        .map_err(|e| e.to_string())?;
    let program = Parser::new(tokens).parse().map_err(|e| e.to_string())?;
    let mut eval = Evaluator::new_without_stdlib();
    let (last, init) = program.statements.split_last().expect("empty program");
    for stmt in init {
        eval.exec_stmt(stmt).map_err(|e| e.to_string())?;
    }
    match last {
        Stmt::Expr(expr) => eval
            .eval_expr(expr)
            .map(|v| format!("{}", v))
            .map_err(|e| e.to_string()),
        other => Err(format!("last statement is not an expression: {:?}", other)),
    }
}

#[test]
fn joins_strings_with_separator() {
    assert_eq!(eval(r#"join(["a", "b", "c"], ", ")"#).unwrap(), "a, b, c");
    assert_eq!(eval(r#"join(["a", "b"], "")"#).unwrap(), "ab");
}

#[test]
fn empty_and_single_element_arrays() {
    assert_eq!(eval(r#"join([], ",")"#).unwrap(), "");
    assert_eq!(eval(r#"join(["only"], ",")"#).unwrap(), "only");
}

#[test]
fn non_string_elements_use_their_string_form() {
    assert_eq!(eval(r#"join([1, 2, 3], "-")"#).unwrap(), "1-2-3");
    assert_eq!(
        eval(r#"join([1, null, true, 2.5, "x"], ",")"#).unwrap(),
        "1,null,true,2.5,x"
    );
    assert_eq!(eval(r#"join([[1, 2], [3]], ";")"#).unwrap(), "[1, 2];[3]");
}

#[test]
fn non_string_separator_is_stringified() {
    assert_eq!(eval(r#"join(["a", "b"], 5)"#).unwrap(), "a5b");
}

#[test]
fn rejects_non_array_first_argument() {
    assert!(eval(r#"join(5, ",")"#).is_err());
    assert!(eval(r#"join("abc", ",")"#).is_err());
}

#[test]
fn rejects_wrong_argument_count() {
    assert!(eval(r#"join(["a"])"#).is_err());
    assert!(eval(r#"join(["a"], ",", "x")"#).is_err());
}

/// Guards against quadratic string building: 200k items took minutes when
/// join concatenated in a loop, and takes milliseconds in a single pass.
#[test]
fn join_scales_linearly() {
    let src = "let items = []\nlet i = 0\nwhile (i < 200000) {\n items.push(\"item\")\n i = i + 1\n}\nlen(join(items, \",\"))";
    let start = Instant::now();
    let out = eval(src).unwrap();
    assert_eq!(out, "999999");
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "join took {:?}",
        start.elapsed()
    );
}
