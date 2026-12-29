use crate::language::GaRules;
use egg::rewrite as rw;

use crate::ring:: { ring_rules };

/**
 * Field is Ring + multiplicative commutativity
 * x, y and z stand for numbers that are not zero
 * NOTE: The geometric algebra is _not_ a field.
 * Geometric Algebra is OVER a Vectorspace of a Field
*/
#[rustfmt::skip]
pub fn field_rules() -> GaRules {
    let mut rules = ring_rules();
    let extra = vec![
    rw!("field_mul_commutative"; "(* ?a ?b)" => "(* ?b ?a)" ),
    // The units, 0 and the inverses are in ring_rules. An inverse is only of what is known not to be 0
    ];
    rules.extend(extra);
    rules
}

egg::test_fn! { field_comm, field_rules(), "(* a (+ 1 b))" =>  "(* (+ b 1) a)"}
egg::test_fn! { field_cancel, field_rules(), "(* a (+ b (neg b)))" =>  "0"}
