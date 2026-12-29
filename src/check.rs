//! Checks every rule on sample values: wherever a rule fires, both sides must have the same value.
//! Values are multivectors of 3D space. An inverse that does not exist gets a value nothing else has,
//! so a rule that cancels it is found.

use crate::language::{GaEGraph, GaLanguage, GaRules};
use egg::{ENodeOrVar, Id, Pattern, PatternAst, RecExpr};

type Value = [f64; 8];

const NO_INVERSE: Value = [17.0, 3.0, -5.0, 11.0, 7.0, -13.0, 19.0, 23.0];

fn number(n: f64) -> Value {
    let mut v = [0.0; 8];
    v[0] = n;
    v
}

/// The sign from sorting the basis vectors of blade `a` followed by those of blade `b`.
fn sign(a: usize, b: usize) -> f64 {
    let swaps: u32 = (1..3).map(|i| ((a >> i) & b).count_ones()).sum();
    if swaps.is_multiple_of(2) { 1.0 } else { -1.0 }
}

fn add(a: Value, b: Value) -> Value {
    std::array::from_fn(|i| a[i] + b[i])
}

fn scale(k: f64, a: Value) -> Value {
    a.map(|x| k * x)
}

fn mul(a: Value, b: Value) -> Value {
    let mut out = [0.0; 8];
    for i in 0..8 {
        for j in 0..8 {
            out[i ^ j] += sign(i, j) * a[i] * b[j];
        }
    }
    out
}

fn close(a: Value, b: Value) -> bool {
    let size = a.iter().chain(&b).fold(1.0_f64, |m, x| m.max(x.abs()));
    a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-9 * size)
}

/// Only of what the samples need: products of vectors, whose value times its reverse is a number.
fn inverse(a: Value) -> Value {
    let reverse: Value = std::array::from_fn(|i| if i.count_ones() >= 2 { -a[i] } else { a[i] });
    let size = mul(a, reverse);
    if size[0] == 0.0 || !close(size, number(size[0])) {
        return NO_INVERSE;
    }
    scale(1.0 / size[0], reverse)
}

fn value(expr: &RecExpr<GaLanguage>, name: &dyn Fn(&str) -> Value) -> Value {
    let mut out: Vec<Value> = vec![];
    for n in expr.as_ref() {
        let arg = |i: usize| out[usize::from(n.children[i])];
        let op = n.op.as_str();
        out.push(match (op, n.children.len()) {
            (_, 0) => op.parse().map(number).unwrap_or_else(|_| name(op)),
            ("+", 2) => add(arg(0), arg(1)),
            ("-", 2) => add(arg(0), scale(-1.0, arg(1))),
            ("-" | "neg", 1) => scale(-1.0, arg(0)),
            ("*", 2) => mul(arg(0), arg(1)),
            ("/", 2) => mul(arg(0), inverse(arg(1))),
            ("inv", 1) => inverse(arg(0)),
            ("sqr", 1) => mul(arg(0), arg(0)),
            ("dot", 2) => scale(0.5, add(mul(arg(0), arg(1)), mul(arg(1), arg(0)))),
            ("hat", 2) => scale(0.5, add(mul(arg(0), arg(1)), scale(-1.0, mul(arg(1), arg(0))))),
            ("magnitude", 1) => number(arg(0).iter().map(|x| x * x).sum::<f64>().sqrt()),
            ("mag2", 1) => number(arg(0).iter().map(|x| x * x).sum()),
            ("invmag2", 1) => inverse(mul(arg(0), arg(0))),
            _ => panic!("no value for {op}"),
        });
    }
    *out.last().unwrap()
}

/// The side of a rule with a name in place of each variable.
fn fill(side: &PatternAst<GaLanguage>, vars: &[egg::Var], names: &[&str]) -> RecExpr<GaLanguage> {
    let mut out = RecExpr::default();
    for n in side.as_ref() {
        out.add(match n {
            ENodeOrVar::ENode(n) => n.clone(),
            ENodeOrVar::Var(v) => GaLanguage::leaf(names[vars.iter().position(|w| w == v).unwrap()]),
        });
    }
    out
}

/// The rules that change a value somewhere, with an example, and how many rules never fired.
/// `samples` gives the names to try and, for each, some values.
fn wrong(rules: GaRules, samples: &[(&str, Vec<Value>)]) -> (Vec<String>, Vec<String>) {
    let mut wrong = vec![];
    let mut idle = vec![];
    for rule in rules {
        let left = rule.searcher.get_pattern_ast().unwrap();
        let right = rule.applier.get_pattern_ast().unwrap();
        let vars = Pattern::new(left.clone()).vars();
        let mut fired = false;
        let mut bad = None;
        for k in 0..samples.len().pow(vars.len() as u32) {
            let pick: Vec<usize> = (0..vars.len()).map(|i| k / samples.len().pow(i as u32) % samples.len()).collect();
            let names: Vec<&str> = pick.iter().map(|&i| samples[i].0).collect();
            let (l, r) = (fill(left, &vars, &names), fill(right, &vars, &names));
            let mut egraph = GaEGraph::default();
            let root: Id = egraph.add_expr(&l);
            egraph.rebuild();
            let found = rule.search(&egraph);
            rule.apply(&mut egraph, &found);
            egraph.rebuild();
            if egraph.lookup_expr(&r) != Some(egraph.find(root)) {
                continue;
            }
            fired = true;
            for shift in 0..4 {
                let name = |s: &str| {
                    let i = samples.iter().position(|(n, _)| *n == s).unwrap();
                    let values = &samples[i].1;
                    values[(shift + i) % values.len()]
                };
                if !close(value(&l, &name), value(&r, &name)) {
                    bad.get_or_insert(format!("{}: {l} is not {r}", rule.name));
                }
            }
        }
        wrong.extend(bad);
        if !fired {
            idle.push(rule.name.to_string());
        }
    }
    (wrong, idle)
}

fn vector(a: f64, b: f64, c: f64) -> Value {
    [0.0, a, b, 0.0, c, 0.0, 0.0, 0.0]
}

/// Values for all names in the language of ga.rs.
fn multivectors() -> Vec<(&'static str, Vec<Value>)> {
    vec![
        ("x", vec![vector(1.0, 2.0, -1.0), vector(0.0, 3.0, 0.5)]),
        ("y", vec![vector(-2.0, 0.5, 1.0), vector(1.0, 0.0, 0.0), vector(0.0, 0.0, -4.0)]),
        ("v", vec![[0.0; 8], vector(2.0, -1.0, 3.0)]),
        ("s", vec![[0.0; 8], number(-3.0), number(0.5)]),
        ("A", vec![[1.0, -2.0, 0.5, 3.0, 2.0, -1.0, 4.0, 1.5], [0.0; 8], [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]]),
        ("0", vec![number(0.0)]),
        ("2", vec![number(2.0)]),
    ]
}

/// In a field every name is a number, and only x and y are known not to be 0.
fn numbers() -> Vec<(&'static str, Vec<Value>)> {
    vec![
        ("x", vec![number(2.0), number(-0.5)]),
        ("y", vec![number(-3.0), number(5.0), number(0.25)]),
        ("a", vec![number(0.0), number(4.0)]),
        ("b", vec![number(1.5), number(0.0), number(-7.0)]),
        ("0", vec![number(0.0)]),
        ("2", vec![number(2.0)]),
    ]
}

/// In a multiplicative group everything has an inverse. Products of vectors do not commute.
fn units() -> Vec<(&'static str, Vec<Value>)> {
    let (x, y) = (vector(1.0, 2.0, -1.0), vector(-2.0, 0.5, 1.0));
    vec![
        ("a", vec![x, mul(x, y)]),
        ("b", vec![y, mul(y, vector(0.0, 1.0, 3.0)), vector(1.0, 0.0, 0.0)]),
        ("c", vec![mul(y, x), vector(0.0, 2.0, 0.0)]),
        ("2", vec![number(2.0)]),
    ]
}

fn all_true(rules: GaRules, samples: Vec<(&'static str, Vec<Value>)>) {
    let (wrong, idle) = wrong(rules, &samples);
    assert!(wrong.is_empty(), "false for some values: {wrong:#?}");
    assert!(idle.is_empty(), "never tried: {idle:?}");
}

#[test]
fn group_add_rules_are_true() {
    all_true(crate::group::group_add_rules(), multivectors());
}

#[test]
fn group_mul_rules_are_true() {
    all_true(crate::group::group_mul_rules(), units());
}

#[test]
fn ring_rules_are_true() {
    all_true(crate::ring::ring_rules(), multivectors());
}

#[test]
fn ga_rules_are_true() {
    all_true(crate::ga::gas_rules(), multivectors());
}

#[test]
fn field_rules_are_true() {
    all_true(crate::field::field_rules(), numbers());
}

/// The check itself must notice a false rule.
#[test]
fn a_false_rule_is_found() {
    let rules = vec![egg::rewrite!("commute"; "(* ?a ?b)" => "(* ?b ?a)")];
    assert_eq!(wrong(rules, &multivectors()).0.len(), 1);
    let rules = vec![egg::rewrite!("cancel"; "(* ?a (inv ?a))" => "1")];
    assert_eq!(wrong(rules, &numbers()).0.len(), 1);
}
