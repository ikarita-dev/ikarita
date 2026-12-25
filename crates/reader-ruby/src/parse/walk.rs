//! The walk of the tree of a code file (27c, "The references", "The
//! resolution"; 27b, "Descriptions"): each `class` and `module` with its
//! full name, each constant reference with the nesting around it, each
//! `require` line, and the comments that fill a whole line. In a tree
//! with an error, only the nodes before the first error count (D229).

use std::collections::{BTreeSet, HashMap, HashSet};

use tree_sitter::{Node, Tree};

use super::doc::{self, Comments};
use super::{
    Decl, REFERENCES, RbFile, Reference, Require, RequireKind, first_error, fixed_text, line_of,
    text, texts_of,
};

/// One `class` or `module` around the node of the walk.
struct Scope {
    /// The start of its body: its name and superclass are outside it.
    body: usize,
    end: usize,
    name: String,
    nesting: u32,
}

/// The state of one walk.
struct Walk<'s> {
    source: &'s str,
    file: RbFile,
    comments: Comments<'s>,
    /// The rows of the declarations, for their doc comments at the end.
    rows: Vec<usize>,
    scopes: Vec<Scope>,
    nestings: HashMap<Vec<String>, u32>,
    seen: HashSet<(String, u32)>,
    defs: BTreeSet<String>,
    /// The kinds of the nodes above the cursor: `Node::parent` searches from
    /// the root, so the walk keeps them itself.
    above: Vec<&'static str>,
}

/// The facts of a tree.
pub(super) fn facts_of(tree: &Tree, source: &str) -> RbFile {
    let limit = first_error(tree).unwrap_or(usize::MAX);
    let mut walk = Walk {
        source,
        file: RbFile {
            partial: limit != usize::MAX,
            nestings: vec![Vec::new()],
            ..RbFile::default()
        },
        comments: Comments::new(),
        rows: Vec::new(),
        scopes: Vec::new(),
        nestings: HashMap::from([(Vec::new(), 0)]),
        seen: HashSet::new(),
        defs: BTreeSet::new(),
        above: Vec::new(),
    };
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        while walk
            .scopes
            .last()
            .is_some_and(|scope| node.start_byte() >= scope.end)
        {
            walk.scopes.pop();
        }
        let parent = walk.above.last().copied();
        let descend = node.start_byte() < limit && walk.node(node, cursor.field_name(), parent);
        if descend && cursor.goto_first_child() {
            walk.above.push(node.kind());
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return walk.finish();
            }
            walk.above.pop();
        }
    }
}

impl<'s> Walk<'s> {
    /// Takes the facts of one node; false when its children give no more.
    fn node(&mut self, node: Node<'_>, field: Option<&str>, parent: Option<&str>) -> bool {
        match (field, parent) {
            (Some("name"), Some("class" | "module")) => return false,
            (Some("left"), Some("assignment" | "operator_assignment"))
                if matches!(node.kind(), "constant" | "scope_resolution") =>
            {
                return false;
            }
            (Some("left"), Some("assignment" | "operator_assignment")) => {}
            _ => {
                if let Some(read) = super::env::read(node, self.source)
                    && !self.full()
                {
                    self.file.env.push(read);
                }
                if node.kind() == "string"
                    && let Some(local) = super::env::local(node, self.source)
                {
                    self.file.locals.push(local);
                }
            }
        }
        match node.kind() {
            "class" | "module" => self.declaration(node),
            "constant" => self.reference(text(node, self.source).to_owned(), node),
            "scope_resolution" => {
                if let Some(name) = constant_path(node, self.source) {
                    self.reference(name, node);
                }
                return false;
            }
            "call" => self.call(node),
            "assignment" => {
                let nesting = self.nesting_of(node);
                if let Some(found) = super::settings::setting(node, self.source, nesting)
                    && !self.full()
                {
                    self.file.settings.push(found);
                }
            }
            "comment" => self.comment(node),
            "method" => {
                if let Some(def) = super::model::def(node, self.source)
                    && !self.full()
                    && self.defs.insert(def.name.clone())
                {
                    self.file.defs.push(def);
                }
            }
            _ => {}
        }
        true
    }

    fn declaration(&mut self, node: Node<'_>) {
        let Some(written) = node
            .child_by_field_name("name")
            .and_then(|name| constant_path(name, self.source))
        else {
            return;
        };
        let name = match (written.strip_prefix("::"), self.scopes.last()) {
            (Some(top), _) => top.to_owned(),
            (None, Some(outer)) => format!("{}::{written}", outer.name),
            (None, None) => written,
        };
        let superclass = node
            .child_by_field_name("superclass")
            .and_then(|superclass| superclass.named_child(0))
            .and_then(|value| constant_path(value, self.source));
        let mut nesting = vec![name.clone()];
        if let Some(outer) = self.scopes.last() {
            nesting.extend(self.file.nestings[outer.nesting as usize].iter().cloned());
        }
        let index = self.nesting(nesting);
        self.file.decls.push(Decl {
            name: name.clone(),
            line: line_of(node),
            top: self.scopes.is_empty(),
            superclass,
            doc: None,
        });
        self.rows.push(node.start_position().row);
        self.scopes.push(Scope {
            body: node
                .child_by_field_name("body")
                .map_or(node.end_byte(), |body| body.start_byte()),
            end: node.end_byte(),
            name,
            nesting: index,
        });
    }

    fn nesting(&mut self, nesting: Vec<String>) -> u32 {
        if let Some(index) = self.nestings.get(&nesting) {
            return *index;
        }
        let index = u32::try_from(self.file.nestings.len()).unwrap_or(u32::MAX);
        self.file.nestings.push(nesting.clone());
        self.nestings.insert(nesting, index);
        index
    }

    /// The nesting of a node: the innermost statement whose body holds
    /// it.
    fn nesting_of(&self, node: Node<'_>) -> u32 {
        self.scopes
            .iter()
            .rev()
            .find(|scope| node.start_byte() >= scope.body)
            .map_or(0, |scope| scope.nesting)
    }

    fn reference(&mut self, name: String, node: Node<'_>) {
        let nesting = self.nesting_of(node);
        if self.seen.contains(&(name.clone(), nesting)) {
            return;
        }
        if self.full() {
            return;
        }
        self.seen.insert((name.clone(), nesting));
        self.file.references.push(Reference {
            name,
            nesting,
            line: line_of(node),
        });
    }

    /// True when the file has its most references and requires.
    fn full(&mut self) -> bool {
        let full = self.file.references.len()
            + self.file.requires.len()
            + self.file.env.len()
            + self.file.associations.len()
            + self.file.defs.len()
            + self.file.shown.len()
            + self.file.settings.len()
            >= REFERENCES;
        self.file.over |= full;
        full
    }

    fn call(&mut self, node: Node<'_>) {
        let Some(method) = node.child_by_field_name("method") else {
            return;
        };
        let name = text(method, self.source);
        let arguments = node.child_by_field_name("arguments");
        if name == "autoload_lib" {
            self.autoload_lib(arguments);
            return;
        }
        let receiver = node.child_by_field_name("receiver");
        if !self.full() {
            let receiver = receiver.map(|receiver| text(receiver, self.source));
            let shown = super::shown::names(node, name, receiver, &self.above, self.source);
            self.file.shown.extend(shown);
        }
        if receiver.is_some() {
            return;
        }
        let nesting = self.nesting_of(node);
        if let Some(found) =
            super::model::association(name, arguments, self.source, line_of(node), nesting)
        {
            if !self.full() {
                self.file.associations.push(found);
            }
            return;
        }
        let (kind, at) = match name {
            "require" => (RequireKind::Require, 0),
            "require_relative" => (RequireKind::Relative, 0),
            "load" => (RequireKind::Load, 0),
            "autoload" => (RequireKind::Require, 1),
            _ => return,
        };
        let Some(argument) = arguments.and_then(|list| list.named_child(at)) else {
            return;
        };
        match fixed_text(argument, self.source) {
            Some(name) if !self.full() => self.file.requires.push(Require {
                kind,
                name,
                line: line_of(node),
            }),
            Some(_) => {}
            None => {
                self.file.dynamic.get_or_insert(line_of(node));
            }
        }
    }

    /// `config.autoload_lib(ignore: %w[assets tasks])`.
    fn autoload_lib(&mut self, arguments: Option<Node<'_>>) {
        let Some(arguments) = arguments else {
            return;
        };
        let mut cursor = arguments.walk();
        for pair in arguments.named_children(&mut cursor) {
            let key = pair
                .child_by_field_name("key")
                .map(|k| text(k, self.source));
            if pair.kind() == "pair"
                && matches!(key, Some("ignore:" | "ignore" | ":ignore"))
                && let Some(names) = pair
                    .child_by_field_name("value")
                    .and_then(|value| texts_of(value, self.source))
            {
                self.file.autoload_ignore.extend(names);
            }
        }
    }

    fn comment(&mut self, node: Node<'_>) {
        let comment = text(node, self.source);
        let start = node.start_position();
        let before = self
            .source
            .get(node.start_byte() - start.column..node.start_byte())
            .unwrap_or("x");
        if before.trim().is_empty() && comment.starts_with('#') {
            self.comments.insert(start.row, comment);
        }
    }

    fn finish(mut self) -> RbFile {
        for (decl, row) in self.file.decls.iter_mut().zip(&self.rows) {
            decl.doc = doc::above(&self.comments, *row);
        }
        let lines: Vec<&str> = self.source.lines().collect();
        self.file.doc = doc::file_comment(&self.comments, &lines);
        super::env::link(&mut self.file.locals, &self.file.env);
        self.file
    }
}

/// The text of a constant path (`Order`, `Billing::Refund`, `::Order`);
/// `None` when a scope is not a constant (`self.class::X`).
pub(super) fn constant_path(node: Node<'_>, source: &str) -> Option<String> {
    let mut names: Vec<&str> = Vec::new();
    let mut current = node;
    let top = loop {
        match current.kind() {
            "constant" => {
                names.push(text(current, source));
                break false;
            }
            "scope_resolution" => {
                let name = current.child_by_field_name("name")?;
                if name.kind() != "constant" {
                    return None;
                }
                names.push(text(name, source));
                match current.child_by_field_name("scope") {
                    None => break true,
                    Some(scope) => current = scope,
                }
            }
            _ => return None,
        }
    };
    names.reverse();
    let path = names.join("::");
    Some(if top { format!("::{path}") } else { path })
}
