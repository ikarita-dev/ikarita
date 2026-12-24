//! The folders that one scope reads or serves (28a, "The second release"): the calls of `std::fs` and `tokio::fs`, `include_str!`, `include_bytes!`, `include_dir!`, `rust-embed`, and the static folders of tower-http, Actix, Rocket and Warp, with the path where the code serves each one.
//!
//! A macro call is read only for its path (28a). No test item is visited.

use std::collections::HashMap;

use syn::visit::{self, Visit};
use syn::{
    Attribute, Expr, ExprCall, ExprMethodCall, ImplItem, ImplItemFn, Item, ItemFn, ItemStruct,
    Macro, TraitItem,
};

use ikarita_model::FolderUse;

use super::UsePath;
use super::address::Locals;
use super::budget::PathBudget;
use crate::attrs::{impl_item_attrs, is_test_item, item_attrs, line, trait_item_attrs};

mod path;

use path::Value;
pub(crate) use path::{Start, Values};

/// One call of the scope that names a folder.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct FoundFolder {
    pub start: Start,
    pub path: String,
    pub open: bool,
    pub used: FolderUse,
    pub line: u32,
}

/// The folders of one scope, and the first line of a read and of a served
/// folder whose path is not a fixed text.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ScopeFolders {
    pub found: Vec<FoundFolder>,
    pub read_dynamic: Option<u32>,
    pub serve_dynamic: Option<u32>,
}

/// The functions of `std::fs` and `tokio::fs` that read a path.
const READS: [&str; 3] = ["read_to_string", "read", "read_dir"];

/// The libraries whose module `fs` has these functions.
const FILES: [&str; 4] = ["std", "tokio", "async_std", "fs_err"];

/// A line and a column.
type Spot = (usize, usize);

/// A served folder, before the path where the code serves it is known.
struct Served {
    spot: Spot,
    value: Option<Value>,
    at: Option<String>,
}

struct Walk<'a, 'b> {
    values: Values<'a>,
    /// Each name of a `use`, with its whole path.
    names: HashMap<&'b str, &'b [String]>,
    budget: &'b PathBudget,
    /// The paths of the `nest` and `scope` calls around the code.
    prefix: Vec<String>,
    served: Vec<Served>,
    /// The path of the call that takes each served folder.
    mounts: HashMap<Spot, String>,
    folders: ScopeFolders,
}

/// The folders of a list of items of one scope. A `mod` item at this level
/// is a scope of its own and is not visited.
pub(super) fn scope_folders(items: &[Item], uses: &[UsePath], budget: &PathBudget) -> ScopeFolders {
    let names = uses.iter().filter_map(|used| {
        let alias = used.alias.as_deref()?;
        Some((alias, used.path.segments.as_slice()))
    });
    let mut walk = Walk {
        values: Values::of(items),
        names: names.collect(),
        budget,
        prefix: Vec::new(),
        served: Vec::new(),
        mounts: HashMap::new(),
        folders: ScopeFolders::default(),
    };
    for item in items.iter().filter(|item| !matches!(item, Item::Mod(_))) {
        walk.visit_item(item);
    }
    walk.finish()
}

fn lowest(first: &mut Option<u32>, at: usize) {
    let at = line(at);
    *first = Some(first.map_or(at, |old| old.min(at)));
}

/// The path of a mount with its prefix: `/a` and `/b` give `/a/b`.
fn mounted(prefix: &[String], path: &str) -> String {
    let mut whole = String::new();
    for piece in prefix.iter().map(String::as_str).chain([path]) {
        let piece = piece.trim_matches('/');
        if !piece.is_empty() {
            whole.push('/');
            whole.push_str(piece);
        }
    }
    if whole.is_empty() {
        "/".to_owned()
    } else {
        whole
    }
}

/// The start of a function name.
fn spot(call: &ExprCall) -> Option<Spot> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let start = function.path.segments.last()?.ident.span().start();
    Some((start.line, start.column))
}

impl<'a> Walk<'a, '_> {
    fn finish(mut self) -> ScopeFolders {
        for served in std::mem::take(&mut self.served) {
            let at = served.at.or_else(|| self.mounts.get(&served.spot).cloned());
            self.add(served.value, FolderUse::Serve(at), served.spot.0);
        }
        self.folders
    }

    fn add(&mut self, value: Option<Value>, used: FolderUse, at: usize) {
        match value {
            Some(Value::Built) => {}
            Some(Value::Path { start, text, open }) => {
                let found = FoundFolder {
                    start,
                    path: text,
                    open,
                    used,
                    line: line(at),
                };
                if self.budget.take() {
                    self.folders.found.push(found);
                }
            }
            None if used == FolderUse::Read => lowest(&mut self.folders.read_dynamic, at),
            None => lowest(&mut self.folders.serve_dynamic, at),
        }
    }

    /// The names of the function of a call, with the first name replaced by
    /// its `use` path.
    fn function(&self, call: &ExprCall) -> Vec<String> {
        let Expr::Path(function) = &*call.func else {
            return Vec::new();
        };
        let mut names: Vec<String> = function
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        if let Some(whole) = names
            .first()
            .and_then(|first| self.names.get(first.as_str()))
        {
            names.splice(..1, whole.iter().cloned());
        }
        names
    }

    /// The folder that a call serves, and the path where, when the call
    /// itself has it (Actix); `None` for each other call.
    fn served(&self, call: &'a ExprCall) -> Option<(Option<Value>, Option<String>)> {
        let names = self.function(call);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let library = *names.first()?;
        let [.., of, last] = names.as_slice() else {
            return None;
        };
        let first = call.args.first()?;
        match (*of, *last) {
            ("ServeDir" | "ServeFile", "new")
            | ("NamedFile", "open" | "open_async")
            | ("StaticFiles", "from")
            | ("FileServer", "from" | "new") => Some((self.values.of_expr(first), None)),
            ("fs", "dir" | "file") if library == "warp" => Some((self.values.of_expr(first), None)),
            ("Files", "new") if library == "actix_files" => {
                let at = self.values.fixed(first);
                let folder = call.args.iter().nth(1)?;
                Some((
                    self.values.of_expr(folder),
                    at.map(|at| mounted(&self.prefix, &at)),
                ))
            }
            _ => None,
        }
    }

    fn reads(&self, call: &ExprCall) -> bool {
        let names = self.function(call);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        match names.as_slice() {
            [library, .., last] if FILES.contains(library) => {
                READS.contains(last) || names.ends_with(&["File", "open"])
            }
            _ => false,
        }
    }

    /// Notes the path of a mount for each served folder in its argument,
    /// also through a name of the function.
    fn mount(&mut self, argument: &'a Expr, path: &str) {
        let mut spots = Spots::default();
        spots.visit_expr(argument);
        for _ in 0..path::NAMES {
            let next: Vec<&'a Expr> = std::mem::take(&mut spots.names)
                .iter()
                .filter_map(|name| self.values.binding(name))
                .collect();
            for value in next {
                spots.visit_expr(value);
            }
        }
        for spot in spots.found {
            self.mounts
                .entry(spot)
                .or_insert_with(|| mounted(&self.prefix, path));
        }
    }
}

/// The calls and the names in an expression.
#[derive(Default)]
struct Spots {
    found: Vec<Spot>,
    names: Vec<String>,
}

impl<'a> Visit<'a> for Spots {
    fn visit_expr_call(&mut self, call: &'a ExprCall) {
        self.found.extend(spot(call));
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'a ExprMethodCall) {
        // A mount inside has its own path.
        if !matches!(
            call.method.to_string().as_str(),
            "nest_service" | "route_service" | "nest" | "mount"
        ) {
            visit::visit_expr_method_call(self, call);
        }
    }

    fn visit_expr_path(&mut self, path: &'a syn::ExprPath) {
        if let Some(name) = path.path.get_ident() {
            self.names.push(name.to_string());
        }
    }
}

/// The path of the `scope("/a")` that starts a chain of method calls.
fn scope_of(mut receiver: &Expr) -> Option<&Expr> {
    while let Expr::MethodCall(call) = receiver {
        receiver = &call.receiver;
    }
    let Expr::Call(call) = receiver else {
        return None;
    };
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    (function.path.segments.last()?.ident == "scope").then(|| call.args.first())?
}

impl<'a> Visit<'a> for Walk<'a, '_> {
    fn visit_attribute(&mut self, _: &'a Attribute) {}

    fn visit_item(&mut self, item: &'a Item) {
        if !is_test_item(item_attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_impl_item(&mut self, item: &'a ImplItem) {
        if !is_test_item(impl_item_attrs(item)) {
            visit::visit_impl_item(self, item);
        }
    }

    fn visit_trait_item(&mut self, item: &'a TraitItem) {
        if !is_test_item(trait_item_attrs(item)) {
            visit::visit_trait_item(self, item);
        }
    }

    fn visit_item_fn(&mut self, item: &'a ItemFn) {
        self.values.enter(Locals::of(&item.block));
        visit::visit_item_fn(self, item);
        self.values.leave();
    }

    fn visit_impl_item_fn(&mut self, item: &'a ImplItemFn) {
        self.values.enter(Locals::of(&item.block));
        visit::visit_impl_item_fn(self, item);
        self.values.leave();
    }

    // `#[derive(RustEmbed)] #[folder = "web/dist"]`.
    fn visit_item_struct(&mut self, item: &'a ItemStruct) {
        if let Some((value, at)) = path::embedded(&item.attrs) {
            self.add(Some(value), FolderUse::Hold, at);
        }
        visit::visit_item_struct(self, item);
    }

    fn visit_macro(&mut self, mac: &'a Macro) {
        if let Some((value, holds)) = self.values.included(mac) {
            let at = mac.path.segments.last();
            let at = at.map_or(0, |name| name.ident.span().start().line);
            let used = if holds {
                FolderUse::Hold
            } else {
                FolderUse::Read
            };
            self.add(value, used, at);
        }
        visit::visit_macro(self, mac);
    }

    fn visit_expr_call(&mut self, call: &'a ExprCall) {
        if let Some((value, at)) = self.served(call) {
            let spot = spot(call).unwrap_or_default();
            self.served.push(Served { spot, value, at });
        } else if self.reads(call)
            && let Some(first) = call.args.first()
        {
            let at = spot(call).unwrap_or_default().0;
            self.add(self.values.of_expr(first), FolderUse::Read, at);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'a ExprMethodCall) {
        let method = call.method.to_string();
        let mut args = call.args.iter();
        let (first, second) = (args.next(), args.next());
        match (method.as_str(), first, second) {
            ("nest_service" | "route_service" | "mount", Some(path), Some(service)) => {
                if let Some(path) = self.values.fixed(path) {
                    self.mount(service, &path);
                }
            }
            ("fallback_service", Some(service), None) => self.mount(service, "/"),
            ("nest", Some(path), Some(router)) => {
                self.visit_expr(&call.receiver);
                let path = self.values.fixed(path);
                let depth = self.prefix.len();
                self.prefix.extend(path);
                self.visit_expr(router);
                self.prefix.truncate(depth);
                return;
            }
            ("service", Some(service), None) => {
                self.visit_expr(&call.receiver);
                let scope = scope_of(&call.receiver).and_then(|path| self.values.fixed(path));
                let depth = self.prefix.len();
                self.prefix.extend(scope);
                self.visit_expr(service);
                self.prefix.truncate(depth);
                return;
            }
            _ => {}
        }
        visit::visit_expr_method_call(self, call);
    }
}

#[cfg(test)]
mod tests;
