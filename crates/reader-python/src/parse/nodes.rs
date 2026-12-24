//! The nodes of a tree as one list: a tree is walked one time, and each rule goes over the list, because a walk of tree-sitter costs more than a parse of a small file and its search of a parent starts at the root.

use std::sync::LazyLock;

use tree_sitter::{Language, Node, Tree};

/// The name of each kind of the grammar, by its number: `Node::kind`
/// measures and checks a text of C at each call.
static KINDS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let language = Language::from(tree_sitter_python::LANGUAGE);
    (0..=u16::MAX)
        .take(language.node_kind_count())
        .map(|at| language.node_kind_for_id(at).unwrap_or_default())
        .collect()
});

/// The kind of a node, as `Node::kind` gives it.
pub(crate) fn kind(node: Node<'_>) -> &'static str {
    match KINDS.get(usize::from(node.kind_id())) {
        Some(kind) => kind,
        // An error has a number outside the grammar.
        None => node.kind(),
    }
}

/// One node of the list.
pub(super) struct Item<'t> {
    pub node: Node<'t>,
    pub kind: &'static str,
    /// The number of nodes above it.
    pub depth: usize,
    /// The place of the node above it; the root has its own place.
    above: usize,
    /// The place after its last node inside.
    next: usize,
}

/// The named nodes of a tree that count, each before the nodes inside it:
/// not an error below the root, and not a node from the byte `limit` on.
pub(super) struct Nodes<'t>(Vec<Item<'t>>);

impl<'t> Nodes<'t> {
    pub(super) fn new(tree: &'t Tree, limit: usize) -> Self {
        let mut list: Vec<Item<'t>> = Vec::new();
        // The places of the nodes that the cursor is in.
        let mut open: Vec<usize> = Vec::new();
        let mut cursor = tree.walk();
        loop {
            let node = cursor.node();
            // A word or a sign of the grammar has no named node inside.
            let counts = node.is_named()
                && node.start_byte() < limit
                && (open.is_empty() || !node.is_error());
            if counts {
                let at = list.len();
                list.push(Item {
                    node,
                    kind: kind(node),
                    depth: open.len(),
                    above: open.last().copied().unwrap_or(at),
                    next: at + 1,
                });
                if cursor.goto_first_child() {
                    open.push(at);
                    continue;
                }
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return Nodes(list);
                }
                if let Some(at) = open.pop() {
                    list[at].next = list.len();
                }
            }
        }
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &Item<'t>> {
        self.0.iter()
    }

    /// Visits each node, with the kinds of the nodes above it; it does not
    /// go into a node that `visit` refuses.
    pub(super) fn each(&self, mut visit: impl FnMut(&Item<'t>, &[&'static str]) -> bool) {
        let mut above: Vec<&'static str> = Vec::new();
        let mut at = 0;
        while let Some(item) = self.0.get(at) {
            above.truncate(item.depth);
            if visit(item, &above) {
                above.push(item.kind);
                at += 1;
            } else {
                at = item.next;
            }
        }
    }

    /// The nodes above a node, the nearest first.
    pub(super) fn above(&self, item: &Item<'t>) -> impl Iterator<Item = &Item<'t>> {
        let up = |item: &Item<'t>| (item.depth > 0).then(|| &self.0[item.above]);
        std::iter::successors(up(item), move |item| up(item))
    }
}

#[cfg(test)]
mod tests {
    use super::{Nodes, kind};
    use crate::parse::PyParser;
    use ikarita_model::CodeParser as _;

    const SOURCE: &str = "import a\n\n\nclass B(a.C):\n    x: int = 1  # one\n\n    def f(self, *b):\n        if b is not None and self not in b:\n            return f\"{b!r}\" % [lambda: 1]\n        print(\"a\" \"b\", b=2)\n";

    #[test]
    fn the_list_has_each_named_node_with_its_kind_and_its_parent() {
        let tree = PyParser::new().expect("a parser").tree(SOURCE);
        let tree = tree.expect("a tree");
        let nodes = Nodes::new(&tree, usize::MAX);
        let mut todo = vec![tree.root_node()];
        let mut count = 0;
        while let Some(node) = todo.pop() {
            assert_eq!(kind(node), node.kind());
            count += usize::from(node.is_named());
            let mut cursor = node.walk();
            todo.extend(node.children(&mut cursor));
        }
        assert_eq!(nodes.iter().count(), count);
        let mut before = 0;
        for item in nodes.iter() {
            let parent = nodes.above(item).next().map(|above| above.node.id());
            assert_eq!(parent, item.node.parent().map(|above| above.id()));
            assert!(before <= item.node.start_byte());
            before = item.node.start_byte();
        }
    }

    #[test]
    fn a_visit_can_refuse_a_node_and_a_list_can_stop() {
        let tree = PyParser::new().expect("a parser").tree(SOURCE);
        let tree = tree.expect("a tree");
        let mut seen = Vec::new();
        Nodes::new(&tree, usize::MAX).each(|item, above| {
            assert_eq!(above.len(), item.depth);
            seen.push(item.kind);
            item.kind == "module"
        });
        assert_eq!(seen, ["module", "import_statement", "class_definition"]);
        let limit = SOURCE.find("class").expect("a class");
        assert!(
            Nodes::new(&tree, limit)
                .iter()
                .all(|item| item.kind != "class_definition")
        );
    }

    #[test]
    fn an_error_is_not_in_the_list_and_its_kind_is_known() {
        let tree = PyParser::new()
            .expect("a parser")
            .tree("a = 1\nb = (]\nc = 2\n");
        let tree = tree.expect("a tree");
        let nodes = Nodes::new(&tree, usize::MAX);
        assert!(
            nodes
                .iter()
                .all(|item| item.depth == 0 || !item.node.is_error())
        );
        let mut todo = vec![tree.root_node()];
        let mut errors = 0;
        while let Some(node) = todo.pop() {
            assert_eq!(kind(node), node.kind());
            errors += usize::from(node.is_error());
            let mut cursor = node.walk();
            todo.extend(node.children(&mut cursor));
        }
        assert!(errors > 0);
    }
}
