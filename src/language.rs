use egg::{Analysis, DidMerge, Id, Subst, SymbolLang, Var, merge_max};

pub type GaLanguage = SymbolLang;
pub type GaRules = Vec<egg::Rewrite<GaLanguage, Invertible>>;
pub type GaEGraph = egg::EGraph<GaLanguage, Invertible>;

/// Works out for every class whether its value is known to have an inverse.
/// Numbers other than 0 have one, and so have x, y and z, which stand for vectors that are not zero.
/// Products, inverses and negations of such values have one too. Nothing is known about a sum.
#[derive(Default, Clone)]
pub struct Invertible;

impl Analysis<GaLanguage> for Invertible {
    type Data = bool;

    fn make(egraph: &mut GaEGraph, enode: &GaLanguage, _id: Id) -> bool {
        let known = |i: usize| egraph[enode.children[i]].data;
        match (enode.op.as_str(), enode.children.len()) {
            ("x" | "y" | "z", 0) => true,
            (op, 0) => op.parse::<f64>().is_ok_and(|n| n.is_finite() && n != 0.0),
            ("neg" | "-" | "inv" | "invmag2", 1) => known(0),
            ("*" | "/", 2) => known(0) && known(1),
            // a dot a is a a
            ("dot", 2) => known(0) && egraph.find(enode.children[0]) == egraph.find(enode.children[1]),
            _ => false,
        }
    }

    fn merge(&mut self, to: &mut bool, from: bool) -> DidMerge {
        merge_max(to, from)
    }
}

/// The condition of a rule that only holds when `var` has an inverse.
pub fn invertible(var: &str) -> impl Fn(&mut GaEGraph, Id, &Subst) -> bool + use<> {
    let var: Var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(s: &str) -> bool {
        let mut egraph = GaEGraph::default();
        let id = egraph.add_expr(&s.parse().unwrap());
        egraph[id].data
    }

    #[test]
    fn what_has_an_inverse() {
        for s in ["2", "x", "(neg 1)", "(* x y)", "(inv (* 2 x))", "(dot x x)", "(/ x 2)"] {
            assert!(known(s), "{s}");
        }
        for s in ["0", "a", "s", "(* x a)", "(+ x y)", "(- x y)", "(dot x y)", "(hat x y)", "(* 0 x)", "(inv 0)"] {
            assert!(!known(s), "{s}");
        }
    }
}
