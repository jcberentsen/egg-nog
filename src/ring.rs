use egg::rewrite as rw;

use crate::language::{GaRules, invertible};

use crate::abelian::*;
use crate::monoid::monoid_mul_rules;

/**
 * Ring rules (Not commutative on *)
 * https://ncatlab.org/nlab/show/ring
 * Combination of Abelian Group(+, 0, neg) and Monoid (*, 1)
 * Also has inv, for the values that are known to have an inverse
*/
#[rustfmt::skip]
pub fn ring_rules() -> GaRules {
    let mut rules = abelian_group_rules();
    rules.extend(monoid_mul_rules()); // not group_mul_rules: 0 has no inverse
    let extra = vec![
    // Inverses, only of what is known to have one
    rw!("ring_mul_inverse_l"; "(* ?a (inv ?a))" => "1" if invertible("?a")),
    rw!("ring_mul_inverse_r"; "(* (inv ?a) ?a)" => "1" if invertible("?a")),
    rw!("ring_double_inverse"; "(inv (inv ?a))" => "?a" if invertible("?a")),
    rw!("ring_inverse_one"; "(inv 1)" => "1"),
    rw!("ring_inverse_product"; "(inv (* ?a ?b))" => "(* (inv ?b) (inv ?a))" if invertible("?a") if invertible("?b")),
    rw!("ring_div_is_inverse"; "(/ ?a ?b)" => "(* ?a (inv ?b))"),

    // Multiplication is distributive with regard to addition
    rw!("ring_distr-l"; "(* ?a (+ ?b ?c) )" => "(+ (* ?a ?b) (* ?a ?c))"),
    rw!("ring_distr-r"; "(* (+ ?b ?c) ?a )" => "(+ (* ?b ?a) (* ?c ?a))"),
    rw!("ring_mul_zero_l"; "(* 0 ?a)" => "0"),
    rw!("ring_mul_zero_r"; "(* ?a 0)" => "0"),
    rw!("ring_mul_neg"; "(* ?a (neg ?b))" => "(neg (* ?a ?b))"),
    rw!("ring_negation"; "(neg ?a)" => "(* (neg 1) ?a)"),
    rw!("ring_neg_square"; "(* (neg 1) (neg 1))" => "1"), // NOTE squint and this looks like squared magnitude
    ];
    rules.extend(extra);
    rules
}

#[rustfmt::skip]
egg::test_fn! { double_neg, ring_rules(), "(neg (neg a))" =>  "a"}
// (neg (neg a))
// (neg (* (neg 1) a))
// (* (neg 1) (* (neg 1) a))
// (* (* (neg 1) (neg 1)) a) -- assoc
// (* 1 a) -- neg 1 * neg 1 = 1
// a
