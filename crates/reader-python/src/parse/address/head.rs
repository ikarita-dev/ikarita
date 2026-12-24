use std::collections::HashSet;

use tree_sitter::Node;

use super::super::collect::{Collector, Piece, pieces};
use super::super::names::Names;
use super::super::{arguments, bare, children, fixed_text, line_of, text};

/// The most names that one text follows, and its most steps.
pub(in crate::parse) const NAMES: usize = 4;
pub(in crate::parse) const STEPS: usize = 64;
/// The default of `os.getenv("X", "https://…")`, and of `config` and `env`.
pub(in crate::parse) fn default<'t>(
    collector: &Collector<'t, '_>,
    names: &Names,
    call: Node<'t>,
) -> Option<(Node<'t>, Node<'t>)> {
    let source = collector.source;
    let function = call.child_by_field_name("function")?;
    let full = names.full(function, source).unwrap_or_default();
    let object = full.split('.').next().unwrap_or_default();
    let reads = matches!(full.as_str(), "os.getenv" | "os.environ.get")
        || matches!(object, "env" | "config" | "decouple");
    let given = arguments(call, source);
    let name = given.plain.first().copied()?;
    let value = given.at(1, &["default"]).filter(|_| reads)?;
    Some((name, value))
}

/// The fixed start of an expression, whether it is the whole text, and the
/// string that gave it.
pub(super) struct Head<'t> {
    pub start: String,
    pub complete: bool,
    pub origin: Node<'t>,
}

pub(super) struct Finder<'c, 't, 's> {
    pub collector: &'c Collector<'t, 's>,
    pub names: &'c Names,
    /// A name that another file gives.
    pub outside: Option<(String, u32)>,
}

impl<'t> Finder<'_, 't, '_> {
    fn open(&mut self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Head<'t>> {
        let head = self.head(node, scope, trail)?;
        Some(Head {
            complete: false,
            ..head
        })
    }

    pub(super) fn head(
        &mut self,
        node: Node<'t>,
        scope: usize,
        trail: &mut Trail,
    ) -> Option<Head<'t>> {
        trail.steps += 1;
        if trail.steps > STEPS {
            return None;
        }
        let source = self.collector.source;
        let node = bare(node);
        let field = |name: &str| node.child_by_field_name(name);
        match node.kind() {
            "string" | "concatenated_string" => {
                let pieces = pieces(node, source)?;
                let mut start = String::new();
                for (at, piece) in pieces.iter().enumerate() {
                    match piece {
                        Piece::Text(text) => start.push_str(text),
                        Piece::Value(value) if at == 0 => {
                            return self.open(*value, scope, trail);
                        }
                        Piece::Value(_) => {
                            return Some(Head {
                                start,
                                complete: false,
                                origin: node,
                            });
                        }
                    }
                }
                Some(Head {
                    start,
                    complete: true,
                    origin: node,
                })
            }
            "binary_operator" => {
                let left = field("left")?;
                match text(field("operator")?, source) {
                    "+" | "/" => self.open(left, scope, trail),
                    // `"%s/v1" % BASE`
                    "%" => {
                        let format = fixed_text(left, source)?;
                        let right = bare(field("right")?);
                        let first = match right.kind() {
                            "tuple" => children(right).first().copied()?,
                            _ => right,
                        };
                        self.template(left, &format, '%', first, scope, trail)
                    }
                    _ => None,
                }
            }
            // `x or "https://…"`: the default.
            "boolean_operator" => {
                let (left, right) = (field("left")?, field("right")?);
                self.head(left, scope, trail)
                    .or_else(|| self.head(right, scope, trail))
            }
            "conditional_expression" => {
                let list = children(node);
                let (yes, no) = (list.first().copied()?, list.get(2).copied()?);
                self.head(yes, scope, trail)
                    .or_else(|| self.head(no, scope, trail))
            }
            "identifier" | "attribute" => {
                let name = text(node, source);
                if trail.names.len() >= NAMES || !trail.names.insert(name.to_owned()) {
                    return None;
                }
                if let Some((at, value)) = self.collector.value(name, scope) {
                    return self.head(value, at, trail);
                }
                let full = self.names.full(node, source)?;
                if full != name || name.contains('.') {
                    self.outside.get_or_insert((full, line_of(node)));
                }
                None
            }
            "call" => self.of_call(node, scope, trail),
            _ => None,
        }
    }

    /// A text with a place for a value at its start: `"{}/v1"`.
    fn template(
        &mut self,
        node: Node<'t>,
        format: &str,
        sign: char,
        first: Node<'t>,
        scope: usize,
        trail: &mut Trail,
    ) -> Option<Head<'t>> {
        if format.starts_with(sign) {
            return self.open(first, scope, trail);
        }
        let end = format.find(sign).unwrap_or(format.len());
        Some(Head {
            start: format[..end].to_owned(),
            complete: end == format.len(),
            origin: node,
        })
    }

    fn of_call(&mut self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Head<'t>> {
        let source = self.collector.source;
        if let Some((_, value)) = default(self.collector, self.names, node) {
            return self.head(value, scope, trail);
        }
        let given = arguments(node, source);
        let object = || {
            let function = node.child_by_field_name("function")?;
            function.child_by_field_name("object")
        };
        match self.collector.called(node) {
            "urljoin" => self.open(*given.plain.first()?, scope, trail),
            "URL" | "Url" | "HttpUrl" | "str" => self.head(*given.plain.first()?, scope, trail),
            "strip" | "rstrip" | "lstrip" | "removesuffix" => self.head(object()?, scope, trail),
            "format" => {
                let object = object()?;
                let format = fixed_text(object, source)?;
                let first = given
                    .plain
                    .first()
                    .copied()
                    .or_else(|| given.named.first().map(|(_, value)| *value))?;
                self.template(object, &format, '{', first, scope, trail)
            }
            _ => None,
        }
    }
}

/// The names that a text followed, and its steps.
#[derive(Default)]
pub(super) struct Trail {
    names: HashSet<String>,
    steps: usize,
}
