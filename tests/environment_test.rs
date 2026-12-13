//! Tests for Environment define/get/set and scope sharing.

use aether_lang::interpreter::environment::{Environment, RuntimeError};
use aether_lang::interpreter::value::Value;
use std::rc::Rc;

/// Renders a variable's value for comparison.
fn show(env: &Environment, name: &str) -> String {
    format!("{}", env.get(name).expect("variable should exist"))
}

#[test]
fn set_updates_existing_variable_in_current_scope() {
    let mut env = Environment::new();
    env.define("x".to_string(), Value::Int(1));
    env.set("x", Value::Int(2)).unwrap();
    assert_eq!(show(&env, "x"), "2");
    assert_eq!(env.bindings().len(), 1);
}

#[test]
fn set_undefined_variable_is_an_error() {
    let mut env = Environment::new();
    let err = env.set("missing", Value::Int(1)).unwrap_err();
    assert_eq!(err, RuntimeError::UndefinedVariable("missing".to_string()));
    assert!(env.bindings().is_empty());
}

#[test]
fn set_reaches_variable_defined_in_parent() {
    let mut parent = Environment::new();
    parent.define("x".to_string(), Value::Int(1));
    let mut child = Environment::with_parent(parent);
    child.set("x", Value::Int(5)).unwrap();
    assert_eq!(show(&child, "x"), "5");
    assert!(child.bindings().is_empty());
}

#[test]
fn set_through_shared_parent_does_not_change_other_holders() {
    let mut base = Environment::new();
    base.define("x".to_string(), Value::Int(1));
    let shared = Rc::new(base);

    let mut child = Environment::with_shared_parent(Rc::clone(&shared));
    child.set("x", Value::Int(9)).unwrap();

    assert_eq!(show(&child, "x"), "9");
    assert_eq!(show(&shared, "x"), "1");
}

#[test]
fn set_keeps_shadowing_local_over_parent() {
    let mut parent = Environment::new();
    parent.define("x".to_string(), Value::Int(1));
    let mut child = Environment::with_parent(parent);
    child.define("x".to_string(), Value::Int(2));
    child.set("x", Value::Int(3)).unwrap();
    assert_eq!(show(&child, "x"), "3");
    let parent = child.take_parent().unwrap();
    assert_eq!(show(&parent, "x"), "1");
}
