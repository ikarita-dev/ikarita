//! The `Gemfile` and the `.gemspec` as data (27a, "The files that the
//! reader reads as data"): only their literal forms, from the tree. The
//! reader runs no code of the repository. In a tree with an error, only
//! the statements before the first error count (D228).

use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Tree};

use super::{first_error, fixed_text, line_of, symbol_or_text, text, texts_of};

/// The blocks of a Gemfile whose gems the reader reads, besides `group`.
const BLOCKS: [&str; 7] = [
    "platforms",
    "platform",
    "source",
    "git",
    "path",
    "install_if",
    "github",
];

/// One `gem` call, or one dependency of a gemspec.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Gem {
    pub name: String,
    /// Its groups; empty for a gem in no group.
    pub groups: Vec<String>,
    /// Its `path:` option.
    pub path: Option<String>,
    /// The first requirement string, as written.
    pub version: Option<String>,
    pub line: u32,
}

/// What the reader takes from a Gemfile.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Gemfile {
    pub gems: Vec<Gem>,
    /// True when it has the line `gemspec`.
    pub gemspec: bool,
    /// The lines of `eval_gemfile` and of a `gem` call in code (27a).
    pub in_code: Vec<u32>,
    pub partial: bool,
}

/// A literal string field of a gemspec, with its line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Field {
    pub text: String,
    pub line: u32,
}

/// What the reader takes from a gemspec.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Gemspec {
    pub name: Option<String>,
    pub summary: Option<Field>,
    pub description: Option<Field>,
    pub executables: Vec<String>,
    pub bindir: Option<String>,
    pub dependencies: Vec<Gem>,
    pub partial: bool,
}

/// The gems of a Gemfile.
pub(super) fn gemfile(tree: &Tree, source: &str) -> Gemfile {
    let limit = first_error(tree).unwrap_or(usize::MAX);
    let mut file = Gemfile {
        partial: limit != usize::MAX,
        ..Gemfile::default()
    };
    // A stack of bodies and their groups, in place of a recursion.
    let mut bodies: Vec<(Node<'_>, Vec<String>)> = vec![(tree.root_node(), Vec::new())];
    while let Some((body, groups)) = bodies.pop() {
        let mut cursor = body.walk();
        let statements: Vec<Node<'_>> = body.named_children(&mut cursor).collect();
        for node in statements.into_iter().rev() {
            if node.end_byte() > limit || node.kind() == "comment" {
                continue;
            }
            statement(node, &groups, source, &mut file, &mut bodies);
        }
    }
    file.gems.sort_by_key(|gem| gem.line);
    file.in_code.sort_unstable();
    file
}

/// One statement of a body of a Gemfile.
fn statement<'t>(
    node: Node<'t>,
    groups: &[String],
    source: &str,
    file: &mut Gemfile,
    bodies: &mut Vec<(Node<'t>, Vec<String>)>,
) {
    if matches!(node.kind(), "if" | "unless" | "then" | "else" | "elsif") {
        bodies.push((node, groups.to_vec()));
        return;
    }
    if node.kind() == "identifier" && text(node, source) == "gemspec" {
        file.gemspec = true;
        return;
    }
    let method = (node.kind() == "call" && node.child_by_field_name("receiver").is_none())
        .then(|| node.child_by_field_name("method"))
        .flatten()
        .map(|method| text(method, source));
    let arguments = node.child_by_field_name("arguments");
    let block_body = node
        .child_by_field_name("block")
        .and_then(|block| block.child_by_field_name("body"));
    match method {
        Some("gem") => {
            if let Some(gem) = gem(node, arguments, groups, source) {
                file.gems.push(gem);
            }
        }
        Some("gemspec") => file.gemspec = true,
        Some("eval_gemfile") => file.in_code.push(line_of(node)),
        Some("group") => {
            let mut inner = groups.to_vec();
            inner.extend(
                arguments
                    .map(|list| names(list, source))
                    .unwrap_or_default(),
            );
            if let Some(body) = block_body {
                bodies.push((body, inner));
            }
        }
        Some(name) if BLOCKS.contains(&name) && block_body.is_some() => {
            bodies.extend(block_body.map(|body| (body, groups.to_vec())));
        }
        _ => in_code(node, source, file),
    }
}

/// The gem of a `gem` call with a literal name.
fn gem(
    node: Node<'_>,
    arguments: Option<Node<'_>>,
    groups: &[String],
    source: &str,
) -> Option<Gem> {
    let arguments = arguments?;
    let mut cursor = arguments.walk();
    let list: Vec<Node<'_>> = arguments.named_children(&mut cursor).collect();
    let name = fixed_text(*list.first()?, source)?;
    let mut gem = Gem {
        name,
        groups: groups.to_vec(),
        path: None,
        version: list.get(1).and_then(|node| fixed_text(*node, source)),
        line: line_of(node),
    };
    for pair in list.iter().filter(|node| node.kind() == "pair") {
        let key = pair
            .child_by_field_name("key")
            .map(|key| text(key, source).trim_matches(|c| c == ':' || c == '"'))
            .unwrap_or_default();
        let Some(value) = pair.child_by_field_name("value") else {
            continue;
        };
        match key {
            "group" | "groups" => match texts_of(value, source) {
                Some(names) => gem.groups.extend(names),
                None => gem.groups.extend(symbol_or_text(value, source)),
            },
            "path" => gem.path = fixed_text(value, source),
            _ => {}
        }
    }
    Some(gem)
}

/// The names of the arguments of `group :development, :test`.
fn names(arguments: Node<'_>, source: &str) -> Vec<String> {
    let mut cursor = arguments.walk();
    arguments
        .named_children(&mut cursor)
        .filter_map(|node| symbol_or_text(node, source))
        .collect()
}

/// The line of each `gem` call in another statement (a loop, a method).
fn in_code(node: Node<'_>, source: &str, file: &mut Gemfile) {
    let mut cursor = node.walk();
    loop {
        let current = cursor.node();
        if current.kind() == "call"
            && current.child_by_field_name("receiver").is_none()
            && current
                .child_by_field_name("method")
                .is_some_and(|method| text(method, source) == "gem")
        {
            file.in_code.push(line_of(current));
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.node() == node {
                return;
            }
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// The fields of a gemspec: in the block of `Gem::Specification.new`.
pub(super) fn gemspec(tree: &Tree, source: &str) -> Gemspec {
    let limit = first_error(tree).unwrap_or(usize::MAX);
    let mut spec = Gemspec {
        partial: limit != usize::MAX,
        ..Gemspec::default()
    };
    let Some(body) = specification_body(tree, source) else {
        return spec;
    };
    let mut cursor = body.walk();
    for node in body.named_children(&mut cursor) {
        if node.end_byte() > limit {
            continue;
        }
        match node.kind() {
            "assignment" => field(node, source, &mut spec),
            "call" => {
                let method = node
                    .child_by_field_name("method")
                    .map(|method| text(method, source));
                if matches!(method, Some("add_dependency" | "add_runtime_dependency"))
                    && let Some(gem) = gem(node, node.child_by_field_name("arguments"), &[], source)
                {
                    spec.dependencies.push(gem);
                }
            }
            _ => {}
        }
    }
    spec
}

/// One `spec.<field> = <literal>` line.
fn field(node: Node<'_>, source: &str, spec: &mut Gemspec) {
    let Some(left) = node
        .child_by_field_name("left")
        .filter(|l| l.kind() == "call")
    else {
        return;
    };
    let Some(value) = node.child_by_field_name("right") else {
        return;
    };
    let name = left
        .child_by_field_name("method")
        .map(|method| text(method, source));
    let literal = || {
        fixed_text(value, source).map(|text| Field {
            text,
            line: line_of(node),
        })
    };
    match name {
        Some("name") => spec.name = fixed_text(value, source),
        Some("summary") => spec.summary = literal(),
        Some("description") => spec.description = literal(),
        Some("bindir") => spec.bindir = fixed_text(value, source),
        Some("executables") => spec.executables = texts_of(value, source).unwrap_or_default(),
        _ => {}
    }
}

/// The body of the block of the first `Gem::Specification.new`.
fn specification_body<'t>(tree: &'t Tree, source: &str) -> Option<Node<'t>> {
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == "call"
            && node
                .child_by_field_name("receiver")
                .is_some_and(|r| text(r, source).trim_start_matches("::") == "Gem::Specification")
            && node
                .child_by_field_name("method")
                .is_some_and(|m| text(m, source) == "new")
        {
            return node
                .child_by_field_name("block")
                .and_then(|block| block.child_by_field_name("body"));
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return None;
            }
        }
    }
}
