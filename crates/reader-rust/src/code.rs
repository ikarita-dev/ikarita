//! What the relations need from the code of one scope (04c): the code of
//! a file without the inline modules in it, or the body of one inline
//! module. A scope holds its `use` paths, the other paths with two names
//! or more, the binding calls and, at the top of a file, the items
//! `extern crate x as y;`. The paths inside attributes, in a visibility
//! and inside a macro call are not visited, and no test item is visited.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use syn::visit::{self, Visit};
use syn::{
    Attribute, Expr, ExprMethodCall, ImplItem, Item, ItemMod, ItemUse, Lit, Path, TraitItem,
    UseTree, VisRestricted,
};

use ikarita_model::StoreKind;

use crate::attrs::{impl_item_attrs, is_test_item, item_attrs, line, trait_item_attrs};
use crate::source::unraw;

mod budget;

#[cfg(test)]
pub(crate) use budget::PATHS;
pub(crate) use budget::{OVER_PATHS, PathBudget};

/// A path as the text writes it, with the line of its place.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct CodePath {
    /// True for a path that starts with `::`.
    pub leading_colon: bool,
    /// The names, without a `r#` prefix.
    pub segments: Vec<String>,
    pub line: u32,
}

/// One path of a `use` item, with the alias that it gives (04c).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct UsePath {
    pub path: CodePath,
    /// The last name, or the name after `as`; `None` for a glob and for
    /// `as _`.
    pub alias: Option<String>,
}

/// One call `<receiver>.<method>(<one argument>)` of a binding method.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BindingCall {
    pub kind: StoreKind,
    /// The text of the literal; `None` when the argument is not a string
    /// literal.
    pub name: Option<String>,
    /// The line of the literal, or of the name of the method when the
    /// argument is not a string literal.
    pub line: u32,
}

/// The code of one scope, in source order.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ScopeCode {
    pub uses: Vec<UsePath>,
    pub paths: Vec<CodePath>,
    pub bindings: Vec<BindingCall>,
    /// `extern crate x as y;` at the top level of a file: (x, y).
    pub externs: Vec<(String, String)>,
    /// Each `mod x { … }` inside a function body or a block: its code is
    /// code of the module, but its `use` items form an alias table of
    /// their own (04c).
    pub inner: Vec<ScopeCode>,
}

/// The binding methods of `worker::Env` and their kinds (04c).
const BINDING_METHODS: [(&str, StoreKind); 5] = [
    ("d1", StoreKind::D1),
    ("bucket", StoreKind::R2),
    ("kv", StoreKind::Kv),
    ("queue", StoreKind::Queue),
    ("durable_object", StoreKind::DurableObject),
];

/// The code of a list of items of one scope. A `mod` item at this level
/// is not visited: it is a module of the tree with a scope of its own, or
/// a module with no part. `top` is true for the items of a file.
pub(crate) fn scope_code(items: &[Item], top: bool, budget: &PathBudget) -> ScopeCode {
    let mut collector = Collector::new(budget);
    for item in items {
        match item {
            Item::Mod(_) => {}
            Item::ExternCrate(extern_crate) if top && !is_test_item(&extern_crate.attrs) => {
                if let Some((_, alias)) = &extern_crate.rename {
                    collector.code.externs.push((
                        unraw(&extern_crate.ident.to_string()),
                        unraw(&alias.to_string()),
                    ));
                }
            }
            other => collector.visit_item(other),
        }
    }
    collector.code
}

/// The code of one scope as it is collected. The same path, and the same
/// `use` path with the same alias, is kept one time, with its lowest line:
/// each copy resolves in the same way, and the facts keep the lowest line
/// (04b, "The memory of the reader"). Each new fact takes one step of
/// the budget of paths of the file (04c).
struct Collector<'b> {
    budget: &'b PathBudget,
    code: ScopeCode,
    /// The index of each path in `code.paths`.
    paths: HashMap<(bool, Vec<String>), usize>,
    /// The index of each `use` path and alias in `code.uses`.
    uses: HashMap<(bool, Vec<String>, Option<String>), usize>,
}

impl<'b> Collector<'b> {
    fn new(budget: &'b PathBudget) -> Self {
        Collector {
            budget,
            code: ScopeCode::default(),
            paths: HashMap::new(),
            uses: HashMap::new(),
        }
    }

    fn path(&mut self, path: CodePath) {
        match self.paths.entry((path.leading_colon, path.segments)) {
            Entry::Occupied(at) => {
                if let Some(kept) = self.code.paths.get_mut(*at.get()) {
                    kept.line = kept.line.min(path.line);
                }
            }
            Entry::Vacant(_) if !self.budget.take() => {}
            Entry::Vacant(at) => {
                let (leading_colon, segments) = at.key().clone();
                at.insert(self.code.paths.len());
                self.code.paths.push(CodePath {
                    leading_colon,
                    segments,
                    line: path.line,
                });
            }
        }
    }

    fn used(&mut self, used: UsePath) {
        let key = (used.path.leading_colon, used.path.segments, used.alias);
        match self.uses.entry(key) {
            Entry::Occupied(at) => {
                if let Some(kept) = self.code.uses.get_mut(*at.get()) {
                    kept.path.line = kept.path.line.min(used.path.line);
                }
            }
            Entry::Vacant(_) if !self.budget.take() => {}
            Entry::Vacant(at) => {
                let (leading_colon, segments, alias) = at.key().clone();
                at.insert(self.code.uses.len());
                self.code.uses.push(UsePath {
                    path: CodePath {
                        leading_colon,
                        segments,
                        line: used.path.line,
                    },
                    alias,
                });
            }
        }
    }
}

impl<'ast> Visit<'ast> for Collector<'_> {
    // The paths inside attributes and derive lists are not visited (04c).
    fn visit_attribute(&mut self, _: &'ast Attribute) {}

    fn visit_vis_restricted(&mut self, _: &'ast VisRestricted) {}

    fn visit_item(&mut self, item: &'ast Item) {
        if !is_test_item(item_attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_impl_item(&mut self, item: &'ast ImplItem) {
        if !is_test_item(impl_item_attrs(item)) {
            visit::visit_impl_item(self, item);
        }
    }

    fn visit_trait_item(&mut self, item: &'ast TraitItem) {
        if !is_test_item(trait_item_attrs(item)) {
            visit::visit_trait_item(self, item);
        }
    }

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        // Only a `mod` item inside a body comes here: the `mod` items of
        // the scope itself are not visited.
        if let Some((_, items)) = &item.content {
            let mut inner = Collector::new(self.budget);
            for inside in items {
                inner.visit_item(inside);
            }
            self.code.inner.push(inner.code);
        }
    }

    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        let mut paths = Vec::new();
        expand(
            &item.tree,
            item.leading_colon.is_some(),
            &mut Vec::new(),
            &mut paths,
        );
        for used in paths {
            self.used(used);
        }
    }

    fn visit_path(&mut self, path: &'ast Path) {
        let leading_colon = path.leading_colon.is_some();
        if leading_colon || path.segments.len() >= 2 {
            let first = match (&path.leading_colon, path.segments.first()) {
                (Some(colon), _) => line(colon.spans[0].start().line),
                (None, Some(segment)) => line(segment.ident.span().start().line),
                (None, None) => 0,
            };
            self.path(CodePath {
                leading_colon,
                segments: path
                    .segments
                    .iter()
                    .map(|segment| unraw(&segment.ident.to_string()))
                    .collect(),
                line: first,
            });
        }
        visit::visit_path(self, path);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let method = call.method.to_string();
        let kind = BINDING_METHODS
            .iter()
            .find(|(name, _)| *name == method)
            .map(|(_, kind)| *kind);
        if let (Some(kind), 1) = (kind, call.args.len())
            && self.budget.take()
        {
            let literal = call.args.first().and_then(|argument| match argument {
                Expr::Lit(literal) => match &literal.lit {
                    Lit::Str(text) => Some((text.value(), line(text.span().start().line))),
                    _ => None,
                },
                _ => None,
            });
            self.code.bindings.push(match literal {
                Some((name, at)) => BindingCall {
                    kind,
                    name: Some(name),
                    line: at,
                },
                None => BindingCall {
                    kind,
                    name: None,
                    line: line(call.method.span().start().line),
                },
            });
        }
        visit::visit_expr_method_call(self, call);
    }
}

/// The paths of a `use` tree (04c): `use a::{b, c::d, self};` gives
/// `a::b`, `a::c::d` and `a`; `use a::b::*;` gives `a::b`; `use a::b as
/// c;` gives `a::b`. The line of a path is the line of its last name.
pub(crate) fn expand(
    tree: &UseTree,
    leading_colon: bool,
    prefix: &mut Vec<String>,
    out: &mut Vec<UsePath>,
) {
    let mut push = |segments: Vec<String>, alias: Option<String>, at: usize| {
        if !segments.is_empty() {
            out.push(UsePath {
                path: CodePath {
                    leading_colon,
                    segments,
                    line: line(at),
                },
                alias: alias.filter(|alias| alias != "_"),
            });
        }
    };
    match tree {
        UseTree::Path(inner) => {
            prefix.push(unraw(&inner.ident.to_string()));
            expand(&inner.tree, leading_colon, prefix, out);
            prefix.pop();
        }
        UseTree::Name(name) => {
            let text = unraw(&name.ident.to_string());
            let at = name.ident.span().start().line;
            if text == "self" {
                push(prefix.clone(), prefix.last().cloned(), at);
            } else {
                let mut segments = prefix.clone();
                segments.push(text.clone());
                push(segments, Some(text), at);
            }
        }
        UseTree::Rename(rename) => {
            let text = unraw(&rename.ident.to_string());
            let alias = unraw(&rename.rename.to_string());
            let at = rename.ident.span().start().line;
            let mut segments = prefix.clone();
            if text != "self" {
                segments.push(text);
            }
            push(segments, Some(alias), at);
        }
        UseTree::Glob(glob) => push(prefix.clone(), None, glob.star_token.spans[0].start().line),
        UseTree::Group(group) => {
            for item in &group.items {
                expand(item, leading_colon, prefix, out);
            }
        }
    }
}

#[cfg(test)]
mod tests;
