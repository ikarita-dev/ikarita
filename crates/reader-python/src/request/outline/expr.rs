//! One expression of the syntax tree as a small one.

use tree_sitter::Node;

use super::body::Maker;
use super::{Call, Ex};
use crate::parse::{children, line_of, node_kind, text};

/// The deepest expression that the outline follows.
const DEEPEST: usize = 120;

impl Maker<'_> {
    pub(super) fn ex(&mut self, node: Node<'_>, depth: usize) -> Ex {
        if depth > DEEPEST || self.left == 0 {
            self.over |= self.left == 0;
            return Ex::Hole;
        }
        self.left -= 1;
        let field = |name: &str| node.child_by_field_name(name);
        let deep = depth + 1;
        match node_kind(node) {
            "identifier" => Ex::Name(text(node, self.source).to_owned()),
            "attribute" => match (field("object"), field("attribute")) {
                (Some(on), Some(name)) => {
                    let name = text(name, self.source).to_owned();
                    Ex::Field(Box::new(self.ex(on, deep)), name)
                }
                _ => Ex::Hole,
            },
            "parenthesized_expression" | "await" | "type" | "list_splat" | "expression_list"
                if children(node).len() == 1 =>
            {
                self.ex(children(node)[0], deep)
            }
            "string" => self.string(node, deep),
            "concatenated_string" => {
                let line = line_of(node);
                sum(self.all(children(node), deep), line)
            }
            "binary_operator" => {
                let sign = field("operator").map_or("", |sign| text(sign, self.source));
                let sides = [field("left"), field("right")];
                let sides = self.all(sides.into_iter().flatten().collect(), deep);
                match sign {
                    "+" => sum(sides, line_of(node)),
                    // `Session | None` in a type.
                    "|" => Ex::Either(sides),
                    // `"... %s" % name`: only the format is known.
                    "%" if matches!(sides.first(), Some(Ex::Text(..) | Ex::Sum(..))) => {
                        percent(sides)
                    }
                    _ => many(sides),
                }
            }
            "conditional_expression" => match children(node).as_slice() {
                [one, test, other] => {
                    let either = Ex::Either(vec![self.ex(*one, deep), self.ex(*other, deep)]);
                    match self.ex(*test, deep) {
                        Ex::Name(_) | Ex::Hole | Ex::Text(..) => either,
                        // Its test runs too.
                        test => {
                            self.more.push(test);
                            either
                        }
                    }
                }
                _ => Ex::Hole,
            },
            "boolean_operator" | "union_type" => Ex::Either(self.all(children(node), deep)),
            // A function of `Depends` or of `with` gives what it yields.
            "yield" => {
                let all = self.all(children(node), deep);
                let at = self.at;
                let line = self.line;
                let own = &mut self.found.functions[at];
                own.gives.extend(all.iter().cloned());
                own.given_at.resize(own.gives.len(), line);
                many(all)
            }
            "named_expression" => self.named(node, deep),
            "call" => self.call(node, deep),
            "list" | "tuple" | "set" | "expression_list" | "pattern_list" => {
                Ex::List(self.all(children(node), deep))
            }
            "dictionary" => {
                let mut all = Vec::new();
                for item in children(node) {
                    let value = item.child_by_field_name("value").unwrap_or(item);
                    all.push(self.ex(value, deep));
                }
                Ex::List(all)
            }
            "subscript" => {
                let Some(on) = field("value") else {
                    return Ex::Hole;
                };
                let mut cursor = node.walk();
                let own = node.children_by_field_name("subscript", &mut cursor);
                let own = own.collect();
                Ex::Index(Box::new(self.ex(on, deep)), self.all(own, deep))
            }
            // `Annotated[Session, Depends(get_db)]` in the place of a type.
            "generic_type" => {
                let all = children(node);
                let Some((on, rest)) = all.split_first() else {
                    return Ex::Hole;
                };
                let rest = rest.iter().flat_map(|own| children(*own)).collect();
                Ex::Index(Box::new(self.ex(*on, deep)), self.all(rest, deep))
            }
            "lambda" => {
                let body = field("body").map(|body| self.ex(body, deep));
                many(body.into_iter().collect())
            }
            "comment" | "integer" | "float" | "true" | "false" | "none" | "ellipsis" => Ex::Hole,
            "list_comprehension"
            | "set_comprehension"
            | "generator_expression"
            | "dictionary_comprehension" => {
                for part in children(node) {
                    if node_kind(part) == "for_in_clause" {
                        self.each(part);
                    }
                }
                many(self.all(children(node), deep))
            }
            _ => many(self.all(children(node), deep)),
        }
    }

    pub(super) fn all(&mut self, nodes: Vec<Node<'_>>, depth: usize) -> Vec<Ex> {
        nodes.into_iter().map(|own| self.ex(own, depth)).collect()
    }

    /// `f"… {name} …"`: a sum of its parts.
    fn string(&mut self, node: Node<'_>, depth: usize) -> Ex {
        let line = line_of(node);
        let mut parts: Vec<Ex> = Vec::new();
        let mut own = String::new();
        let mut cursor = node.walk();
        let nodes: Vec<Node<'_>> = node.children(&mut cursor).collect();
        let start = nodes.first().map_or("", |own| text(*own, self.source));
        let is_raw = start.contains(['r', 'R']);
        if start.contains(['b', 'B']) {
            return Ex::Hole;
        }
        for part in nodes {
            match node_kind(part) {
                "string_content" => self.content(part, is_raw, &mut own),
                "interpolation" => {
                    if !own.is_empty() {
                        parts.push(Ex::Text(std::mem::take(&mut own), line));
                    }
                    let value = part.child_by_field_name("expression");
                    parts.push(value.map_or(Ex::Hole, |value| self.ex(value, depth)));
                }
                _ => {}
            }
        }
        if parts.is_empty() {
            return Ex::Text(own, line);
        }
        if !own.is_empty() {
            parts.push(Ex::Text(own, line));
        }
        Ex::Sum(parts, line)
    }

    /// The text of a string with the meaning of `\n`, `\"` and `{{`.
    fn content(&self, node: Node<'_>, is_raw: bool, into: &mut String) {
        let all = text(node, self.source);
        let mut at = 0;
        let mut cursor = node.walk();
        for sign in node.named_children(&mut cursor) {
            let start = sign.start_byte() - node.start_byte();
            into.push_str(all.get(at..start).unwrap_or_default());
            at = sign.end_byte() - node.start_byte();
            let own = text(sign, self.source);
            match own {
                _ if is_raw => into.push_str(own),
                "\\n" => into.push('\n'),
                "\\r" | "\\t" => into.push(' '),
                "\\\n" => {}
                "{{" => into.push('{'),
                "}}" => into.push('}'),
                _ => into.push_str(own.strip_prefix('\\').unwrap_or(own)),
            }
        }
        into.push_str(all.get(at..).unwrap_or_default());
    }

    pub(super) fn call(&mut self, node: Node<'_>, depth: usize) -> Ex {
        let Some(callee) = node.child_by_field_name("function") else {
            return Ex::Hole;
        };
        let mut call = Call {
            callee: self.ex(callee, depth),
            line: line_of(node),
            ..Call::default()
        };
        let list = node.child_by_field_name("arguments");
        // `any(x for x in y)` has no list of arguments.
        let all = list.map_or_else(Vec::new, |list| {
            if node_kind(list) == "argument_list" {
                children(list)
            } else {
                vec![list]
            }
        });
        let is_open = |own: &Node<'_>| node_kind(*own).ends_with("_splat");
        call.is_open = all.iter().any(is_open);
        for own in all {
            let named = own.child_by_field_name("name");
            match (node_kind(own), named, own.child_by_field_name("value")) {
                ("keyword_argument", Some(name), Some(value)) => {
                    let name = text(name, self.source).to_owned();
                    if let Some(flag) = flag(value) {
                        call.flags.push((name.clone(), flag));
                    }
                    let value = self.ex(value, depth);
                    call.named.push((name, value));
                }
                _ => {
                    let own = self.ex(own, depth);
                    call.args.push(own);
                }
            }
        }
        Ex::Call(Box::new(call))
    }
}

pub(super) fn flag(node: Node<'_>) -> Option<bool> {
    let kind = node_kind(node);
    ["true", "false"].contains(&kind).then_some(kind == "true")
}

/// A sum of texts: two texts side by side are one.
fn sum(parts: Vec<Ex>, line: u32) -> Ex {
    let mut all: Vec<Ex> = Vec::new();
    for part in parts {
        let inner = match part {
            Ex::Sum(own, _) => own,
            other => vec![other],
        };
        for own in inner {
            match (all.last_mut(), own) {
                (Some(Ex::Text(before, _)), Ex::Text(next, _)) => before.push_str(&next),
                (_, own) => all.push(own),
            }
        }
    }
    if all.len() == 1 && matches!(all[0], Ex::Text(..)) {
        return all.remove(0);
    }
    Ex::Sum(all, line)
}

/// `"SELECT … FROM %s" % table`: a hole for each value.
fn percent(sides: Vec<Ex>) -> Ex {
    let mut sides = sides.into_iter();
    let (format, values) = (sides.next(), sides.next());
    let mut values = match values {
        Some(Ex::List(all)) => all,
        other => other.into_iter().collect(),
    }
    .into_iter();
    let (Some(Ex::Text(format, line)), true) = (format, true) else {
        return Ex::Many(values.collect());
    };
    let mut parts = Vec::new();
    let mut rest = format.as_str();
    while let Some((before, after)) = rest.split_once('%') {
        parts.push(Ex::Text(before.to_owned(), line));
        if let Some(after) = after.strip_prefix('%') {
            parts.push(Ex::Text("%".to_owned(), line));
            rest = after;
            continue;
        }
        parts.push(values.next().unwrap_or_default());
        rest = after
            .find(|c: char| c.is_ascii_alphabetic())
            .map_or("", |at| &after[at + 1..]);
    }
    parts.push(Ex::Text(rest.to_owned(), line));
    sum(parts, line)
}

/// The expressions that say something; a hole for none.
pub(super) fn many(mut all: Vec<Ex>) -> Ex {
    all.retain(|own| *own != Ex::Hole);
    if all.is_empty() {
        Ex::Hole
    } else {
        Ex::Many(all)
    }
}
