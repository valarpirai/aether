//! Pins call-environment and closure scoping behaviour.
//!
//! Closures capture a snapshot of their defining scope. Assignments made inside
//! a call never reach the defining scope. These tests guard that behaviour while
//! the environment representation changes.

use aether_lang::interpreter::Evaluator;
use aether_lang::lexer::Scanner;
use aether_lang::parser::ast::Stmt;
use aether_lang::parser::Parser;

/// Runs every statement but the last, then evaluates the last expression.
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
fn recursion_returns_correct_value() {
    let src = "fn fib(n) {\n if (n < 2) { return n }\n return fib(n - 1) + fib(n - 2)\n}\nfib(15)";
    assert_eq!(eval(src).unwrap(), "610");
}

#[test]
fn assignment_to_global_inside_function_does_not_leak() {
    let src = "let g = 1\nfn bump() {\n g = g + 1\n return g\n}\nfn probe() {\n let a = bump()\n return [a, g]\n}\nprobe()";
    assert_eq!(eval(src).unwrap(), "[2, 1]");
}

#[test]
fn closure_counter_does_not_persist_state() {
    let src = "fn make() {\n let n = 0\n return fn() {\n n = n + 1\n return n\n }\n}\nfn probe() {\n let c = make()\n return [c(), c(), c()]\n}\nprobe()";
    assert_eq!(eval(src).unwrap(), "[1, 1, 1]");
}

#[test]
fn closure_sees_snapshot_not_later_assignment() {
    let src = "fn probe() {\n let local = 5\n fn read_local() { return local }\n local = 6\n return read_local()\n}\nprobe()";
    assert_eq!(eval(src).unwrap(), "5");
}

#[test]
fn function_expression_call_with_args() {
    let src = "fn probe() {\n let f = fn(a) { return a * 2 }\n return f(21)\n}\nprobe()";
    assert_eq!(eval(src).unwrap(), "42");
}

#[test]
fn error_inside_call_restores_caller_scope() {
    let src = "fn boom() { throw \"x\" }\nfn probe() {\n let v = 7\n let caught = 0\n try { boom() } catch (e) { caught = e }\n return [caught, v]\n}\nprobe()";
    assert_eq!(eval(src).unwrap(), "[x, 7]");
}

#[test]
fn undefined_variable_in_call_is_an_error() {
    assert!(eval("fn f() { return nope }\nf()").is_err());
}
