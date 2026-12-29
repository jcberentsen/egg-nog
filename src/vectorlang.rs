use egg::{rewrite as rw, *};

define_language! {
    /// Syntax
    /// Scalars 0 1 2 a b c
    /// Vectors x y z u v w
    /// (u + v)
    /// (a + b)
    /// See: https://docs.rs/egg/0.11.0/egg/macro.define_language.html
    /// Ref https://github.com/uwplse/szalinski/blob/master/src/cad.rs
    pub enum VectorLang {
        Scalar(Scalar), // TODO we probably want a more advanced scalar type
        "+" = Add([Id; 2]), // Can we constrain the children to Scalars here
        Symbol(Symbol),
    }
}

pub type EGraph = egg::EGraph<VectorLang, ConstantFold>;
pub type Rewrite = egg::Rewrite<VectorLang, ConstantFold>;
pub type Lang = VectorLang;

use ordered_float::NotNan;
pub type Scalar = NotNan<f64>;

/// Meta data for constant tracking
/// See https://github.com/egraphs-good/egg/blob/master/tests/math.rs
#[derive(Default)]
pub struct ConstantFold;
impl Analysis<Lang> for ConstantFold {
    type Data = Option<Scalar>;

    fn merge(&mut self, to: &mut Self::Data, from: Self::Data) -> DidMerge {
        merge_option(to, from, |c1, c2| {
            assert_eq!(*c1, c2); // holds because only exact sums are folded
            DidMerge(false, false)
        })
    }

    fn make(egraph: &mut EGraph, enode: &Lang, _id: Id) -> Self::Data {
        let x = |i: &Id| egraph[*i].data;
        Some(match enode {
            Lang::Scalar(c) => *c,
            Lang::Add([a, b]) => exact_sum(x(a)?, x(b)?)?,
            //Math::Sub([a, b]) => x(a)? - x(b)?,
            //Math::Mul([a, b]) => x(a)? * x(b)?,
            //Math::Div([a, b]) if x(b) != Some(0.0.into()) => x(a)? / x(b)?,
            _ => return None,
        })
    }

    fn modify(egraph: &mut EGraph, id: Id) {
        if let Some(c) = egraph[id].data {
            let added = egraph.add(Lang::Scalar(c));
            egraph.union(id, added);
            // to not prune, comment this out
            // egraph[id].nodes.retain(|n| n.is_leaf());

            assert!(
                !egraph[id].nodes.is_empty(),
                "empty eclass! {:#?}",
                egraph[id]
            );
            #[cfg(debug_assertions)]
            egraph[id].assert_unique_leaves();
        }
    }
}


/// The sum, or None when it is rounded or too large. A rounded sum depends on the order of the terms,
/// and the rules reorder them.
fn exact_sum(a: Scalar, b: Scalar) -> Option<Scalar> {
    let (a, b) = (a.into_inner(), b.into_inner());
    let sum = a + b;
    let from_b = sum - a;
    let lost = (a - (sum - from_b)) + (b - from_b);
    if lost == 0.0 { NotNan::new(sum).ok() } else { None }
}

/// Rules for VectorLang
#[rustfmt::skip]
pub fn rules() -> Vec<egg::Rewrite<VectorLang, ConstantFold>> {vec![
    rw!("monoid_add_unit_l"; "(+ ?a 0)" => "?a" ),
    rw!("monoid_add_unit_r"; "(+ 0 ?a)" => "?a" ),
    rw!("monoid_add_associative_l"; "(+ ?a (+ ?b ?c)))" => "(+ (+ ?a ?b) ?c))"),
    rw!("monoid_add_associative_r"; "(+ (+ ?a ?b) ?c))" => "(+ ?a (+ ?b ?c)))" ),
    rw!("abelian_group_add_commutative"; "(+ ?a ?b)" => "(+ ?b ?a)" ),
]}

egg::test_fn! { scalar_parse, rules(), "0" =>  "0"}
egg::test_fn! { scalar_parse_pi, rules(), "3.14" =>  "3.14"}
egg::test_fn! { vector_parse, rules(), "u" =>  "u"}
egg::test_fn! { sum_constant_fold, rules(), "(+ 1 1)" =>  "2"}
// Types. Some arrows don't exist
// scalar + scalar is ok but
// scalar + vector is only available in GA
//

egg::test_fn! { sum_commutes, rules(), "(+ u v)" =>  "(+ v u)"}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &str) -> Runner<VectorLang, ConstantFold> {
        Runner::default().with_expr(&s.parse().unwrap()).run(&rules())
    }

    #[test]
    fn sums_that_round_differently_do_not_panic() {
        // (0.1 + 0.2) + 0.3 and 0.1 + (0.2 + 0.3) differ in the last digit
        let r = run("(+ 0.1 (+ 0.2 0.3))");
        assert_eq!(r.egraph[r.roots[0]].data, None);
        let r = run("(+ 0.5 (+ 0.25 1))");
        assert_eq!(r.egraph[r.roots[0]].data, NotNan::new(1.75).ok());
    }

    #[test]
    fn sums_too_large_for_a_number_do_not_panic() {
        run("(+ (+ 1e308 1e308) (+ -1e308 -1e308))");
    }
}
