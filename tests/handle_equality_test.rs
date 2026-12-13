//! Network handles compare by identity: a handle equals itself and nothing else.

use aether_lang::interpreter::Evaluator;
use aether_lang::lexer::Scanner;
use aether_lang::parser::ast::Stmt;
use aether_lang::parser::Parser;

/// Runs every statement but the last, then returns the last expression as text.
fn eval(source: &str) -> String {
    let tokens = Scanner::new(source).scan_tokens().expect("lex");
    let program = Parser::new(tokens).parse().expect("parse");
    let mut eval = Evaluator::new_without_stdlib();
    let (last, init) = program.statements.split_last().expect("empty program");
    for stmt in init {
        eval.exec_stmt(stmt).expect("exec");
    }
    match last {
        Stmt::Expr(expr) => format!("{}", eval.eval_expr(expr).expect("eval")),
        other => panic!("last statement is not an expression: {:?}", other),
    }
}

#[test]
fn tcp_connection_equals_itself_only() {
    let src = "let a = tcp_connect(\"127.0.0.1:9\")\nlet b = tcp_connect(\"127.0.0.1:9\")\n[a == a, a != a, a == b, a != b]";
    assert_eq!(eval(src), "[true, false, false, true]");
}

#[test]
fn tcp_server_equals_itself_only() {
    let src = "let s = tcp_listen(\"127.0.0.1:0\")\nlet t = tcp_listen(\"127.0.0.1:0\")\n[s == s, s == t]";
    assert_eq!(eval(src), "[true, false]");
}

#[test]
fn udp_socket_equals_itself_only() {
    let src =
        "let u = udp_bind(\"127.0.0.1:0\")\nlet v = udp_bind(\"127.0.0.1:0\")\n[u == u, u == v]";
    assert_eq!(eval(src), "[true, false]");
}

#[test]
fn handle_never_equals_a_different_type() {
    let src = "let a = tcp_connect(\"127.0.0.1:9\")\n[a == 1, a == null, a == \"x\"]";
    assert_eq!(eval(src), "[false, false, false]");
}
