//! The outline of a file.

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Tree;

use super::body::Maker;
use super::{Function, MOST, Outline};

/// The outline of a file that parses.
pub(crate) fn outline(tree: &Tree, source: &str) -> Outline {
    let mut maker = Maker {
        source,
        found: Outline {
            functions: vec![Function::default()],
            ..Outline::default()
        },
        left: MOST,
        over: false,
        at: 0,
        class: None,
        more: Vec::new(),
        line: 0,
        given: BTreeMap::new(),
        changed: BTreeSet::new(),
        joins: BTreeSet::new(),
        news: BTreeMap::new(),
    };
    maker.block(tree.root_node());
    maker.found.over = maker.over;
    maker.found
}
