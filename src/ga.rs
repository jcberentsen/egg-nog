use crate::language::{GaEGraph, GaRules, invertible};
use egg::rewrite as rw;
use egg::{Id, Subst, Var};

use crate::ring:: { ring_rules };

/// Holds when `var` is a number, a magnitude or one of the scalar names, s and t.
fn is_scalar(var: &str) -> impl Fn(&mut GaEGraph, Id, &Subst) -> bool + use<> {
    let var: Var = var.parse().unwrap();
    move |egraph, _, subst| {
        egraph[subst[var]].nodes.iter().any(|n| {
            let op = n.op.as_str();
            match n.children.len() {
                0 => op == "s" || op == "t" || op.parse::<f64>().is_ok_and(f64::is_finite),
                1 => op == "magnitude" || op == "mag2",
                _ => false,
            }
        })
    }
}

/// Holds when `var` is one of the vector names: a lowercase letter other than s and t.
fn is_vector(var: &str) -> impl Fn(&mut GaEGraph, Id, &Subst) -> bool + use<> {
    let var: Var = var.parse().unwrap();
    move |egraph, _, subst| {
        egraph[subst[var]].nodes.iter().any(|n| {
            let op = n.op.as_str();
            n.children.is_empty() && op.len() == 1 && op.as_bytes()[0].is_ascii_lowercase() && op != "s" && op != "t"
        })
    }
}

/**
 * Geometric Algebra (GAS) language
 * What the rules know about names:
 * s,t and numbers are scalars. Only these commute with everything
 * x,y,z are vectors that are not zero, so they have an inverse
 * other lowercase letters (a,b,c .. u,v,w) are vectors, which may be zero
 *
 * Only a convention, no rule depends on it:
 * All uppercase are Multivectors
 * e0,e1,e2.... are basis vectors |e_n| = 1
 * e01, e02, e12, e_m_n are bivectors
 * I is the pseudoscalar e012
*/
#[rustfmt::skip]
pub fn gas_rules() -> GaRules {
    let mut rules = ring_rules();

    let extra = vec![
    rw!("double"; "(+ ?a ?a)" => "(* 2 ?a)"),
    // contraction
    rw!("square"; "(sqr ?a)" => "(* ?a ?a)"),
    rw!("square_collect"; "(* ?a ?a)" => "(sqr ?a)"),
    rw!("contraction"; "(sqr ?a)" => "(sqr (magnitude ?a))" if is_vector("?a")), // magnitude is scalar!
    rw!("magnitude_squared"; "(sqr (magnitude ?a))" => "(mag2 ?a)"),

    // Vector fundamental
    rw!("vector_product"; "(* ?a ?b)" => "(+ (dot ?a ?b) (hat ?a ?b))"),
    rw!("dot_self"; "(dot ?a ?a)" => "(* ?a ?a)"),
    rw!("vector_commutative_dot"; "(dot ?a ?b)" => "(dot ?b ?a)"),

    // scalars commute with everything
    rw!("scalar_commute_l"; "(* ?s ?a)" => "(* ?a ?s)" if is_scalar("?s")),
    rw!("scalar_commute_r"; "(* ?a ?s)" => "(* ?s ?a)" if is_scalar("?s")),

    // hat
    rw!("hat"; "(hat ?a ?b)" => "(* (inv 2) (- (* ?a ?b) (* ?b ?a)))"),
    rw!("hat_reverse"; "(hat ?a ?b)" => "(hat (neg ?b) ?a)"),
    rw!("hat_cancel"; "(hat ?a ?a)" => "0"),

    // Vector inverse, only of what is known to have one
    rw!("vector_inverse"; "(inv ?v)" => "(* (inv (dot ?v ?v)) ?v)" if invertible("?v")),
    rw!("vector_invmag2"; "(inv (dot ?v ?v))" => "(invmag2 ?v)" if invertible("?v")),
    rw!("vector_toinv_l"; "(* (invmag2 ?v) ?v)" => "(inv ?v)" if invertible("?v")),
    rw!("vector_toinv_r"; "(* ?v (invmag2 ?v))" => "(inv ?v)" if invertible("?v")),
    ];
    rules.extend(extra);
    rules
}

egg::test_fn! { add_commute, gas_rules(), "(+ a b)" =>  "(+ b a)"}
egg::test_fn! { right_unit, gas_rules(), "(* b 1)" =>  "b"}
egg::test_fn! { left_unit, gas_rules(), "(* 1 b)" =>  "b"}
egg::test_fn! { cancel, gas_rules(), "(- a a)" =>  "0"}
egg::test_fn! { cancel_inv, gas_rules(), "(* x (inv x))" =>  "1"}

egg::test_fn! { dist1_g1, gas_rules(), "(* A (+ B C))" => "(+ (* A B) (* A C))" }
egg::test_fn! { dist2_g1, gas_rules(), "(* (+ B C) A)" => "(+ (* B A) (* C A))" }
egg::test_fn! { dist_g1_scalar1, gas_rules(), "(* (* s A) B)" => "(* A (* s B))" }
egg::test_fn! { dist_g1_scalar2, gas_rules(),  "(* A (* s B))" => "(* s (* A B))" }
egg::test_fn! { assoc, gas_rules(), "(* A (* B C))" => "(* (* A B) C)"}

egg::test_fn! { vector_metric1, gas_rules(), "(* a a)" => "(dot a a)" }
egg::test_fn! { vector_metric2, gas_rules(), "(dot a a)" => "(sqr (magnitude a))"}
egg::test_fn! { vector_metric3, gas_rules(), "(dot a a)" => "(mag2 a)" }

egg::test_fn! { vector_product_fundamental, gas_rules(), "(* u v)"=> "(+ (dot u v) (hat u v))"}
egg::test_fn! { product_cancel, gas_rules(), "(- (* a a) (* a a))"=> "0"}
egg::test_fn! { inv_cancel, gas_rules(), "(* (inv 2) (- a a))"=> "0"}
egg::test_fn! { hat_cancel, gas_rules(), "(hat a a)"=> "0"}
egg::test_fn! { vector_inverse, gas_rules(), "(inv x)" => "(* (invmag2 x) x)"}

egg::test_fn! { challenging, gas_rules(), "(* (inv (dot x x)) x)" => "(inv x)" }
egg::test_fn! { challenging_scalar_commute, gas_rules(), "(* x (inv (dot x x)))" => "(inv x)" }
// We probably need to add Analysis about scalars, vectors, multivectors, even, odd
// So far there is one for what has an inverse: Invertible in language.rs

#[cfg(test)]
mod tests {
    use super::*;
    use egg::{RecExpr, Runner, SymbolLang};

    /// Whether the rules make two expressions equal within a bounded run.
    fn proves(a: &str, b: &str) -> bool {
        proves_beside(a, a, b)
    }

    /// The same, with a further expression in the e-graph.
    fn proves_beside(other: &str, a: &str, b: &str) -> bool {
        let parse = |s: &str| -> RecExpr<SymbolLang> { s.parse().unwrap() };
        let runner = Runner::default()
            .with_expr(&parse(a))
            .with_expr(&parse(b))
            .with_expr(&parse(other))
            .with_iter_limit(8)
            .with_node_limit(20_000)
            .with_time_limit(std::time::Duration::from_secs(20))
            .run(&gas_rules());
        runner.egraph.find(runner.roots[0]) == runner.egraph.find(runner.roots[1])
    }

    #[test]
    fn vectors_do_not_commute() {
        assert!(!proves("(* u v)", "(* v u)"));
    }

    #[test]
    fn only_scalars_commute() {
        assert!(proves("(* s A)", "(* A s)"));
        assert!(proves("(* 2 A)", "(* A 2)"));
        assert!(!proves("(* A B)", "(* B A)"));
        assert!(!proves("(* (* s A) B)", "(* (* s B) A)"));
    }

    #[test]
    fn hat_of_two_vectors_is_not_zero() {
        assert!(!proves("(hat u v)", "0"));
    }

    #[test]
    fn hat_changes_sign_when_swapped() {
        assert!(proves("(hat u v)", "(hat (neg v) u)"));
        assert!(proves("(hat u v)", "(neg (hat v u))"));
    }

    #[test]
    fn inverse_rules_hold_for_any_nonzero_vector() {
        assert!(proves("(inv y)", "(* (invmag2 y) y)"));
        assert!(proves("(* z (inv (dot z z)))", "(inv z)"));
    }

    #[test]
    fn only_what_has_an_inverse_is_cancelled() {
        assert!(proves("(* (* x y) (inv (* x y)))", "1"));
        assert!(proves("(inv (inv (* 2 x)))", "(* 2 x)"));
        // v may be zero, and so may a sum
        assert!(!proves("(* v (inv v))", "1"));
        assert!(!proves("(inv (inv v))", "v"));
        assert!(!proves("(* (+ x y) (inv (+ x y)))", "1"));
        assert!(!proves("(inv v)", "(* (inv (dot v v)) v)"));
        assert!(!proves("(inv (dot v v))", "(invmag2 v)"));
        assert!(!proves("(* (invmag2 v) v)", "(inv v)"));
        assert!(!proves("(* v (invmag2 v))", "(inv v)"));
    }

    #[test]
    fn an_inverse_of_zero_does_not_make_zero_equal_one() {
        assert!(!proves_beside("(* 0 (inv 0))", "0", "1"));
        assert!(!proves_beside("(* (inv (- a a)) (- a a))", "0", "1"));
    }
}
