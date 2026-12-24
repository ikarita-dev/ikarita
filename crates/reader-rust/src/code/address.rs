//! The addresses of one scope (22a, D301 to D305): each string literal of
//! the code that is no attribute and no test, also at the first level of a
//! macro; the request calls and the head of their arguments, through the
//! bindings of the same function and the `const` and `static` items of the
//! scope, at most 4 names. Only the host of an address is kept.

use std::collections::{HashMap, HashSet};

use ikarita_model::{Address, address_of};
use proc_macro2::{TokenStream, TokenTree};
use syn::visit::{self, Visit};
use syn::{
    Attribute, Expr, ExprCall, ExprMethodCall, ImplItem, ImplItemFn, Item, ItemFn, Lit, LitStr,
    Local, Macro, Pat, TraitItem,
};

use crate::attrs::{impl_item_attrs, is_test_item, item_attrs, line, trait_item_attrs};

mod head;

/// One address of the scope, or one variable that a request call reads.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct FoundAddress {
    pub host: String,
    pub request: bool,
    pub variable: Option<String>,
    pub line: u32,
}

/// The addresses of one scope and the first line of a string whose host
/// is not a fixed text.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ScopeAddresses {
    pub addresses: Vec<FoundAddress>,
    pub host_dynamic: Option<u32>,
}

/// The names of a request call (22a, "A request call").
const REQUEST: [&str; 11] = [
    "get", "post", "put", "patch", "delete", "head", "request", "fetch", "uri", "base_url", "Url",
];

fn is_request_name(name: &str) -> bool {
    REQUEST.contains(&name) || name.starts_with("fetch_")
}

/// The place of a string: its line and column.
type Spot = (usize, usize);

fn spot(text: &LitStr) -> Spot {
    let start = text.span().start();
    (start.line, start.column)
}

/// The string literals at the first level of the tokens of a macro.
fn macro_strings(tokens: &TokenStream) -> Vec<LitStr> {
    tokens
        .clone()
        .into_iter()
        .filter_map(|tree| match tree {
            TokenTree::Literal(literal) => {
                match syn::parse2::<Lit>(TokenTree::Literal(literal).into()) {
                    Ok(Lit::Str(text)) => Some(text),
                    _ => None,
                }
            }
            _ => None,
        })
        .collect()
}

/// The fixed start of a format string, up to its first `{` that is not
/// `{{`, and whether it has no such `{`. A plain string of another macro
/// with a `{` is rare.
pub(crate) fn format_start(text: &str) -> (String, bool, Option<&str>) {
    let mut start = String::new();
    let mut rest = text;
    loop {
        match rest.find(['{', '}']) {
            None => {
                start.push_str(rest);
                return (start, true, None);
            }
            Some(at) => {
                start.push_str(&rest[..at]);
                let doubled = rest[at..].starts_with("{{") || rest[at..].starts_with("}}");
                if doubled {
                    start.push_str(&rest[at..=at]);
                    rest = &rest[at + 2..];
                } else if rest[at..].starts_with('{') {
                    let inside = rest[at + 1..].split('}').next().unwrap_or_default();
                    return (start, false, Some(inside));
                } else {
                    start.push('}');
                    rest = &rest[at + 1..];
                }
            }
        }
    }
}

/// The binding of each `let` with one name in a function.
#[derive(Default)]
pub(super) struct Locals<'a> {
    names: HashMap<String, &'a Expr>,
}

impl<'a> Locals<'a> {
    /// The bindings of the body of a function.
    pub(super) fn of(block: &'a syn::Block) -> HashMap<String, &'a Expr> {
        let mut locals = Locals::default();
        locals.visit_block(block);
        locals.names
    }
}

impl<'a> Visit<'a> for Locals<'a> {
    fn visit_local(&mut self, local: &'a Local) {
        let pat = match &local.pat {
            Pat::Type(typed) => &*typed.pat,
            other => other,
        };
        if let (Pat::Ident(ident), Some(init)) = (pat, &local.init) {
            self.names
                .entry(ident.ident.to_string())
                .or_insert(&init.expr);
        }
        visit::visit_local(self, local);
    }

    fn visit_item(&mut self, _: &'a Item) {}
}

/// The walk of one scope.
struct Walk<'a> {
    top: HashMap<String, &'a Expr>,
    functions: Vec<HashMap<String, &'a Expr>>,
    strings: Vec<(Spot, String, bool)>,
    reached: HashSet<Spot>,
    found: ScopeAddresses,
}

/// The addresses of a list of items of one scope. A `mod` item at this
/// level is a scope of its own and is not visited.
pub(crate) fn scope_addresses(items: &[Item]) -> ScopeAddresses {
    let mut top = HashMap::new();
    for item in items {
        let (name, expr) = match item {
            Item::Const(item) => (item.ident.to_string(), &*item.expr),
            Item::Static(item) => (item.ident.to_string(), &*item.expr),
            _ => continue,
        };
        top.entry(name).or_insert(expr);
    }
    let mut walk = Walk {
        top,
        functions: Vec::new(),
        strings: Vec::new(),
        reached: HashSet::new(),
        found: ScopeAddresses::default(),
    };
    for item in items.iter().filter(|item| !matches!(item, Item::Mod(_))) {
        walk.visit_item(item);
    }
    walk.finish()
}

impl Walk<'_> {
    fn finish(mut self) -> ScopeAddresses {
        for (at, start, complete) in std::mem::take(&mut self.strings) {
            match address_of(&start, complete) {
                Address::Host(host) if !self.reached.contains(&at) => {
                    self.found.addresses.push(FoundAddress {
                        host,
                        request: false,
                        variable: None,
                        line: line(at.0),
                    });
                }
                Address::NotFixed => {
                    let first = self.found.host_dynamic.get_or_insert(line(at.0));
                    *first = (*first).min(line(at.0));
                }
                _ => {}
            }
        }
        self.found
    }

    /// The heads of the arguments of a request call.
    fn request<'e>(&mut self, arguments: impl Iterator<Item = &'e Expr>, at: usize) {
        for argument in arguments {
            let Some(head) = self.head(argument, &mut HashSet::new()) else {
                continue;
            };
            if let Some(variable) = head.variable {
                self.found.addresses.push(FoundAddress {
                    host: String::new(),
                    request: true,
                    variable: Some(variable),
                    line: line(at),
                });
                continue;
            }
            let Some(origin) = head.origin else {
                continue;
            };
            if let Address::Host(host) = address_of(&head.start, head.complete) {
                self.reached.insert(origin);
                self.found.addresses.push(FoundAddress {
                    host,
                    request: true,
                    variable: None,
                    line: line(origin.0),
                });
            }
        }
    }

    fn string(&mut self, text: &LitStr, format: bool) {
        let value = text.value();
        let (start, complete) = if format {
            let (start, complete, _) = format_start(&value);
            (start, complete)
        } else {
            (value, true)
        };
        self.strings.push((spot(text), start, complete));
    }
}

impl<'a> Visit<'a> for Walk<'a> {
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
        self.functions.push(Locals::of(&item.block));
        visit::visit_item_fn(self, item);
        self.functions.pop();
    }

    fn visit_impl_item_fn(&mut self, item: &'a ImplItemFn) {
        self.functions.push(Locals::of(&item.block));
        visit::visit_impl_item_fn(self, item);
        self.functions.pop();
    }

    fn visit_lit_str(&mut self, text: &'a LitStr) {
        self.string(text, false);
    }

    fn visit_macro(&mut self, mac: &'a Macro) {
        for (index, text) in macro_strings(&mac.tokens).iter().enumerate() {
            self.string(text, index == 0);
        }
        visit::visit_macro(self, mac);
    }

    fn visit_expr_call(&mut self, call: &'a ExprCall) {
        if let Expr::Path(function) = &*call.func
            && let Some(last) = function.path.segments.last()
            && is_request_name(&last.ident.to_string())
        {
            let at = last.ident.span().start().line;
            self.request(call.args.iter(), at);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'a ExprMethodCall) {
        if is_request_name(&call.method.to_string()) {
            let at = call.method.span().start().line;
            self.request(call.args.iter(), at);
        }
        visit::visit_expr_method_call(self, call);
    }
}

#[cfg(test)]
mod tests;
