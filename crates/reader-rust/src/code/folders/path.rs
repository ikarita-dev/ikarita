//! The path of an expression (28a, D713): where it starts and its fixed text, through `Path::new`, `join`, `format!`, `concat!`, `env!("CARGO_MANIFEST_DIR")` and the names of the function and of the scope, at most 4.

use std::collections::{HashMap, HashSet};

use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Item, Lit, LitStr, Macro, Meta, Token};

use ikarita_model::whole_folder;

/// The most names that one path follows (28a, D542).
pub(super) const NAMES: usize = 4;

/// The folder where a path starts (28a, D713).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Start {
    /// The folder of the source file: `include_str!`, `include_bytes!`.
    File,
    /// The folder of the crate.
    Crate,
    /// The folder where the program starts, which the code does not say.
    Run,
}

/// What an expression gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// A fixed path, or its fixed start when `open`.
    Path {
        start: Start,
        text: String,
        open: bool,
    },
    /// A path to what a build writes (`OUT_DIR`): no folder of the
    /// repository.
    Built,
}

/// The text of a path while it is read.
#[derive(Clone)]
struct Text {
    start: Start,
    text: String,
    open: bool,
    built: bool,
}

impl Text {
    fn new(start: Start, text: &str) -> Self {
        Text {
            start,
            text: text.to_owned(),
            open: false,
            built: false,
        }
    }

    /// Adds a text, or the fact that something not fixed follows.
    fn push(&mut self, next: Option<Text>) {
        if self.open {
            return;
        }
        match next {
            Some(next) => {
                self.text.push_str(&next.text);
                self.open = next.open;
                self.built |= next.built;
            }
            None => self.open = true,
        }
    }

    fn value(self) -> Value {
        if self.built {
            return Value::Built;
        }
        let mut text = self.text;
        if self.start != Start::Run {
            text = text.trim_start_matches('/').to_owned();
        }
        if self.open {
            text = whole_folder(&text).to_owned();
        }
        Value::Path {
            start: self.start,
            text,
            open: self.open,
        }
    }
}

/// The values of the names that a path can use.
pub(crate) struct Values<'a> {
    top: HashMap<String, &'a Expr>,
    functions: Vec<HashMap<String, &'a Expr>>,
}

/// The types whose `new` or `from` gives the path of its argument.
const PATHS: [&str; 5] = ["Path", "PathBuf", "String", "Utf8Path", "Utf8PathBuf"];

/// The methods that give the path that they get.
const SAME: [&str; 14] = [
    "to_string",
    "to_owned",
    "into",
    "as_ref",
    "as_path",
    "as_str",
    "to_path_buf",
    "clone",
    "canonicalize",
    "unwrap",
    "expect",
    "unwrap_or_default",
    "display",
    "to_string_lossy",
];

impl<'a> Values<'a> {
    pub(super) fn of(items: &'a [Item]) -> Self {
        let mut top = HashMap::new();
        for item in items {
            let (name, expr) = match item {
                Item::Const(item) => (item.ident.to_string(), &*item.expr),
                Item::Static(item) => (item.ident.to_string(), &*item.expr),
                _ => continue,
            };
            top.entry(name).or_insert(expr);
        }
        Values {
            top,
            functions: Vec::new(),
        }
    }

    pub(super) fn enter(&mut self, names: HashMap<String, &'a Expr>) {
        self.functions.push(names);
    }

    pub(super) fn leave(&mut self) {
        self.functions.pop();
    }

    pub(super) fn binding(&self, name: &str) -> Option<&'a Expr> {
        self.functions
            .last()
            .and_then(|names| names.get(name))
            .or_else(|| self.top.get(name))
            .copied()
    }

    /// The path of an expression; `None` when its start is not fixed.
    pub(super) fn of_expr(&self, expr: &Expr) -> Option<Value> {
        self.text(expr, &mut HashSet::new()).map(Text::value)
    }

    /// The whole text of an expression, for the path of a route.
    pub(super) fn fixed(&self, expr: &Expr) -> Option<String> {
        let text = self.text(expr, &mut HashSet::new())?;
        (!text.open && !text.built && text.start == Start::Run).then_some(text.text)
    }

    /// The path of `include_str!`, `include_bytes!` or `include_dir!`, and
    /// whether the macro holds a folder; `None` for each other macro.
    pub(super) fn included(&self, mac: &Macro) -> Option<(Option<Value>, bool)> {
        let name = mac.path.segments.last()?.ident.to_string();
        let start = match name.as_str() {
            "include_str" | "include_bytes" => Start::File,
            "include_dir" => {
                let text = mac.parse_body::<LitStr>().ok()?;
                return Some((Some(from_manifest(&text.value())), true));
            }
            _ => return None,
        };
        let list = arguments(mac)?;
        let text = self.text(list.first()?, &mut HashSet::new()).map(|text| {
            let start = if text.start == Start::Run {
                start
            } else {
                text.start
            };
            Text { start, ..text }.value()
        });
        Some((text, false))
    }

    fn name(&self, name: String, names: &mut HashSet<String>) -> Option<Text> {
        if names.len() >= NAMES || !names.insert(name.clone()) {
            return None;
        }
        self.text(self.binding(&name)?, names)
    }

    fn text(&self, expr: &Expr, names: &mut HashSet<String>) -> Option<Text> {
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Some(Text::new(Start::Run, &text.value())),
                _ => None,
            },
            Expr::Reference(inner) => self.text(&inner.expr, names),
            Expr::Paren(inner) => self.text(&inner.expr, names),
            Expr::Group(inner) => self.text(&inner.expr, names),
            Expr::Try(inner) => self.text(&inner.expr, names),
            Expr::Await(inner) => self.text(&inner.base, names),
            Expr::Path(path) if path.qself.is_none() => {
                self.name(path.path.get_ident()?.to_string(), names)
            }
            Expr::Binary(binary) if matches!(binary.op, syn::BinOp::Add(_)) => {
                let mut text = self.text(&binary.left, names)?;
                text.push(self.text(&binary.right, names));
                Some(text)
            }
            Expr::Macro(mac) => self.macro_text(&mac.mac, names),
            Expr::Call(call) => {
                let Expr::Path(function) = &*call.func else {
                    return None;
                };
                let mut last = function.path.segments.iter().rev();
                let name = last.next()?.ident.to_string();
                if name == "current_dir" {
                    return Some(Text::new(Start::Run, ""));
                }
                let of = last.next()?.ident.to_string();
                let path = PATHS.contains(&of.as_str()) && matches!(name.as_str(), "new" | "from");
                path.then(|| self.text(call.args.first()?, names))?
            }
            Expr::MethodCall(call) => {
                let mut text = self.text(&call.receiver, names)?;
                let method = call.method.to_string();
                if method == "join" {
                    let next = self.text(call.args.first()?, names);
                    // A whole path takes the place of the first one.
                    if let Some(next) = next.as_ref().filter(|next| next.text.starts_with('/')) {
                        return Some(next.clone());
                    }
                    if !text.open && !text.text.is_empty() {
                        text.text.push('/');
                    }
                    text.push(next);
                    return Some(text);
                }
                SAME.contains(&method.as_str()).then_some(text)
            }
            _ => None,
        }
    }

    fn macro_text(&self, mac: &Macro, names: &mut HashSet<String>) -> Option<Text> {
        match mac.path.segments.last()?.ident.to_string().as_str() {
            "env" => {
                let name = arguments(mac)?.first().and_then(literal)?;
                let mut text = Text::new(Start::Crate, "");
                text.built = name != "CARGO_MANIFEST_DIR";
                Some(text)
            }
            "concat" => {
                let list = arguments(mac)?;
                let mut list = list.iter();
                let mut text = self.text(list.next()?, names)?;
                for next in list {
                    text.push(self.text(next, names));
                }
                Some(text)
            }
            "format" => self.format(&arguments(mac)?, names),
            "relative" => {
                let path = arguments(mac)?.first().and_then(literal)?;
                Some(Text::new(Start::Crate, &path))
            }
            "include_dir" => {
                let Value::Path { start, text, open } =
                    from_manifest(&mac.parse_body::<LitStr>().ok()?.value())
                else {
                    return None;
                };
                Some(Text {
                    start,
                    text,
                    open,
                    built: false,
                })
            }
            _ => None,
        }
    }

    /// The text of `format!`, up to the first value that is not fixed.
    fn format(
        &self,
        list: &Punctuated<Expr, Token![,]>,
        names: &mut HashSet<String>,
    ) -> Option<Text> {
        let value = list.first().and_then(literal)?;
        let mut rest = value.as_str();
        let mut positions = list.iter().skip(1);
        let mut text: Option<Text> = None;
        while !rest.is_empty() && text.as_ref().is_none_or(|text| !text.open) {
            let at = rest.find('{').unwrap_or(rest.len());
            if at > 0 {
                let piece = Text::new(Start::Run, &rest[..at]);
                match &mut text {
                    Some(text) => text.push(Some(piece)),
                    None => text = Some(piece),
                }
            }
            let Some((name, after)) = rest[at..].strip_prefix('{').and_then(|r| r.split_once('}'))
            else {
                break;
            };
            rest = after;
            let name = name.split(':').next().unwrap_or_default().trim();
            let next = if name.is_empty() {
                positions.next().and_then(|expr| self.text(expr, names))
            } else {
                self.name(name.to_owned(), names)
            };
            match &mut text {
                Some(text) => text.push(next),
                None => text = Some(next?),
            }
        }
        text
    }
}

fn arguments(mac: &Macro) -> Option<Punctuated<Expr, Token![,]>> {
    mac.parse_body_with(Punctuated::parse_terminated).ok()
}

fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(text) => Some(text.value()),
            _ => None,
        },
        _ => None,
    }
}

/// A path of `include_dir!` or `rust-embed`: from the folder of the crate,
/// also with `$CARGO_MANIFEST_DIR` before it. Another variable is a folder
/// of a build.
fn from_manifest(path: &str) -> Value {
    let rest = path
        .strip_prefix("$CARGO_MANIFEST_DIR")
        .or_else(|| path.strip_prefix("${CARGO_MANIFEST_DIR}"));
    if rest.is_none() && path.contains('$') {
        return Value::Built;
    }
    let mut text = Text::new(Start::Crate, rest.unwrap_or(path));
    if rest.is_none() && path.starts_with('/') {
        text.start = Start::Run;
    }
    text.value()
}

/// The folder of `rust-embed`, from the attributes of a struct with
/// `derive(RustEmbed)` or `derive(Embed)`, with its line.
pub(super) fn embedded(attrs: &[Attribute]) -> Option<(Value, usize)> {
    let derives = attrs.iter().any(|attr| match &attr.meta {
        Meta::List(list) if list.path.is_ident("derive") => list
            .parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            .is_ok_and(|paths| {
                paths.iter().any(|path| {
                    path.segments
                        .last()
                        .is_some_and(|name| name.ident == "RustEmbed" || name.ident == "Embed")
                })
            }),
        _ => false,
    });
    if !derives {
        return None;
    }
    attrs.iter().find_map(|attr| match &attr.meta {
        Meta::NameValue(pair) if pair.path.is_ident("folder") => {
            let at = attr.pound_token.span.start().line;
            Some((from_manifest(&literal(&pair.value)?), at))
        }
        _ => None,
    })
}
