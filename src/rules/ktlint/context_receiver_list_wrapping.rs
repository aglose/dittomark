//! `standard:context-receiver-list-wrapping` (`ContextReceiverListWrappingRule`): as
//! `context-receiver-wrapping`, for a `context(…)` list of context parameters: it is followed by a
//! line break (unless it is the type of a function's parameter), and one that does not fit within
//! `max_line_length` puts each parameter, and its `)`, on a line of its own; so does a type
//! argument list anywhere in a context list (receivers' included) that does not fit.

use super::context_receiver_wrapping::{is_parameter_function_type, visit_list, visit_type_arguments, Kind};
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const KIND: Kind = Kind {
    element: K::ValueParameter,
    after: "Expected a newline after the context parameter",
    before_element: "Newline expected before context parameter as max line length is violated",
    before_projection: "Newline expected before context parameter type projection as max line length is violated",
};

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:context-receiver-list-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ContextReceiverList, K::TypeArgumentList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let max = super::spacing2_util::max_line_length(out);
        if tree.k(n) == K::ContextReceiverList {
            // A list without context receivers.
            if !tree.children(n).any(|c| tree.k(c) == K::TypeReference) {
                let excluded = is_parameter_function_type(f, n, &[K::Fun]);
                visit_list(f, n, &KIND, excluded, max, out);
            }
        } else if tree.ancestor(n, &[K::ContextReceiverList]).is_some() {
            visit_type_arguments(f, n, &KIND, max, out);
        }
    }
}
