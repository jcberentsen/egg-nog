//! What the rules should be able to prove, and what they must not.

use crate::language::{GaLanguage, GaRules, Invertible};
use egg::{RecExpr, Runner};

fn equal(runner: &Runner<GaLanguage, Invertible>) -> bool {
    runner.egraph.find(runner.roots[0]) == runner.egraph.find(runner.roots[1])
}

/// Whether the rules make `a` and `b` equal, with `other` in the e-graph too.
fn proves(rules: GaRules, other: &str, a: &str, b: &str) -> bool {
    let parse = |s: &str| -> RecExpr<GaLanguage> { s.parse().unwrap() };
    let runner = Runner::<_, Invertible>::default()
        .with_expr(&parse(a))
        .with_expr(&parse(b))
        .with_expr(&parse(other))
        .with_hook(|r| if equal(r) { Err("proved".into()) } else { Ok(()) })
        .run(&rules);
    equal(&runner)
}

fn all(rules: fn() -> GaRules, goals: &[(&str, &str)]) {
    let missing: Vec<_> = goals.iter().filter(|(a, b)| !proves(rules(), a, a, b)).collect();
    assert!(missing.is_empty(), "not proved: {missing:?}");
}

#[test]
fn field_does_not_make_zero_equal_one() {
    assert!(!proves(crate::field::field_rules(), "(* 0 (inv 0))", "0", "1"));
    assert!(!proves(crate::field::field_rules(), "(* a (inv a))", "(* a (inv a))", "1"));
}

#[test]
fn group_add_goals() {
    all(crate::group::group_add_rules, &[
        ("(neg 0)", "0"),
        ("(neg (+ a b))", "(+ (neg b) (neg a))"),
        ("(+ (+ a b) (neg b))", "a"),
    ]);
}

#[test]
fn group_mul_goals() {
    all(crate::group::group_mul_rules, &[
        ("(inv 1)", "1"),
        ("(inv (* a b))", "(* (inv b) (inv a))"),
        ("(* (* a b) (inv b))", "a"),
        ("(/ a a)", "1"),
    ]);
    assert!(!proves(crate::group::group_mul_rules(), "1", "(* a b)", "(* b a)"));
    assert!(!proves(crate::group::group_mul_rules(), "1", "(inv (* a b))", "(* (inv a) (inv b))"));
}

#[test]
fn ring_goals() {
    all(crate::ring::ring_rules, &[
        ("(* 0 a)", "0"),
        ("(* a 0)", "0"),
        ("(neg 0)", "0"),
        ("(neg (+ a b))", "(+ (neg a) (neg b))"),
        ("(* a (neg b))", "(neg (* a b))"),
        ("(* (neg a) (neg b))", "(* a b)"),
        ("(+ (* a b) (* a c))", "(* a (+ b c))"),
        ("(+ (* b a) (* c a))", "(* (+ b c) a)"),
        ("(- a (- b c))", "(+ (- a b) c)"),
        ("(inv (* x y))", "(* (inv y) (inv x))"),
        ("(inv 1)", "1"),
        ("(/ x x)", "1"),
    ]);
    assert!(!proves(crate::ring::ring_rules(), "1", "(* a b)", "(* b a)"));
}

#[test]
fn field_goals() {
    all(crate::field::field_rules, &[
        ("(* x (inv x))", "1"),
        ("(/ (* a x) x)", "a"),
        ("(inv (* x y))", "(* (inv x) (inv y))"),
        ("(+ (* a b) (* c a))", "(* a (+ b c))"),
    ]);
}

#[test]
fn ga_goals() {
    all(crate::ga::gas_rules, &[
        ("(sqr a)", "(* a a)"),
        ("(sqr (+ 1 A))", "(+ 1 (+ A (+ A (* A A))))"),
        ("(dot a a)", "(sqr (magnitude a))"),
        ("(dot a a)", "(mag2 a)"),
        ("(* (magnitude A) B)", "(* B (magnitude A))"),
    ]);
    // I squared is -1, and its magnitude is 1
    assert!(!proves(crate::ga::gas_rules(), "1", "(sqr I)", "(mag2 I)"));
}
