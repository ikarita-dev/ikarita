//! The macros of a class (33h): `before_action :set_repair, only: :show`, a
//! scope, and the blocks that hold methods.

use tree_sitter::Node;

use super::super::constant::constant_path;
use super::super::{fixed_text, line_of, symbol_or_text, text};
use super::{At, Macro, Member, Walk, last_of};

impl Walk<'_> {
    /// A call with no receiver in the code of a class, and a skip of a
    /// callback in a method. True when nothing more is to read.
    pub(super) fn is_macro(&mut self, node: Node<'_>, at: At) -> bool {
        let Some(name) = node.child_by_field_name("method") else {
            return false;
        };
        let name = text(name, self.source);
        if at.method && !name.ends_with("_action") && !self.is_step(node, at) {
            return false;
        }
        let mut found = Macro {
            name: name.to_owned(),
            nesting: at.nesting,
            within: at.method.then(|| self.out.members[at.member].name.clone()),
            ..Macro::default()
        };
        if let Some(arguments) = node.child_by_field_name("arguments") {
            let mut cursor = arguments.walk();
            for argument in arguments.named_children(&mut cursor) {
                if argument.kind() == "hash_splat_argument" {
                    found.options.push(("**".to_owned(), Vec::new()));
                } else if argument.kind() == "pair" {
                    let key = argument.child_by_field_name("key");
                    let own = argument.child_by_field_name("value");
                    if let (Some(key), Some(own)) = (key, own) {
                        let key = text(key, self.source).trim_matches([':', '"', '\'']);
                        let all = if matches!(key, "only" | "except") {
                            actions(own, self.source)
                        } else {
                            words(own, self.source)
                        };
                        found.options.push((key.to_owned(), all));
                    }
                } else {
                    found.args.extend(words(argument, self.source));
                }
            }
        }
        for own in &self.around {
            if !at.method && found.option(&own.0).is_none() {
                found.options.push(own.clone());
            }
        }
        let first = found.args.first().cloned();
        let block = node.child_by_field_name("block");
        self.items += 1;
        if let ("with_options", false, Some(block)) = (name, at.method, block) {
            self.field(node, "arguments", at);
            let around = std::mem::replace(&mut self.around, found.options);
            self.field(block, "body", at);
            self.around = around;
            return true;
        }
        // `validate do … end` is a method with no name of its own.
        let is_hook = !at.method
            && ["before_", "after_", "around_", "validate"]
                .iter()
                .any(|start| name.starts_with(start));
        if is_hook && first.is_none() {
            let own = format!("{name} {}", line_of(node));
            found.args.push(own.clone());
            self.out.macros.push(found);
            let member = self.member(Member {
                name: own,
                nesting: at.nesting,
                first: line_of(node),
                last: last_of(node),
                ..Member::default()
            });
            let at = At {
                member,
                method: true,
                ..at
            };
            self.field(node, "arguments", at);
            if let Some(block) = block {
                self.field(block, "body", at);
            }
            return true;
        }
        self.out.macros.push(found);
        if at.method {
            return false;
        }
        match (name, first) {
            ("scope", Some(first)) => {
                let member = self.member(Member {
                    name: format!("self.{first}"),
                    nesting: at.nesting,
                    first: line_of(node),
                    last: last_of(node),
                    scope: true,
                    ..Member::default()
                });
                let at = At {
                    member,
                    method: true,
                    ..at
                };
                self.field(node, "arguments", at);
                true
            }
            ("class_methods", _) => {
                if let Some(block) = block {
                    let at = At {
                        of_class: true,
                        ..at
                    };
                    self.field(block, "body", at);
                }
                true
            }
            ("included" | "prepended", _) => {
                if let Some(block) = block {
                    self.field(block, "body", at);
                }
                true
            }
            _ => false,
        }
    }

    /// True for a statement in a method of the class: a class that calls the
    /// method runs it (`def allow_guests(**options)`).
    fn is_step(&self, node: Node<'_>, at: At) -> bool {
        let own = &self.out.members[at.member];
        let parent = node.parent().map_or("", |parent| parent.kind());
        own.name.starts_with("self.")
            && !own.scope
            && matches!(parent, "body_statement" | "block_body" | "then" | "else")
    }

    /// `allow_guests` alone, in a class or in a method of the class.
    pub(super) fn bare(&mut self, node: Node<'_>, at: At) {
        let parent = node.parent().map_or("", |parent| parent.kind());
        let name = text(node, self.source);
        let in_class = !at.method && matches!(parent, "body_statement" | "block_body");
        let is_word = matches!(name, "private" | "public" | "protected" | "module_function");
        if !is_word && (in_class || (at.method && self.is_step(node, at))) {
            self.out.macros.push(Macro {
                name: name.to_owned(),
                nesting: at.nesting,
                within: at.method.then(|| self.out.members[at.member].name.clone()),
                options: if at.method {
                    Vec::new()
                } else {
                    self.around.clone()
                },
                ..Macro::default()
            });
        }
    }

    /// `base.before_action :check` in `def self.included(base)`.
    pub(super) fn is_of_base(&self, node: Node<'_>, at: At) -> bool {
        let field = |name: &str| node.child_by_field_name(name);
        self.out.members[at.member].name == "self.included"
            && field("receiver").is_some_and(|own| own.kind() == "identifier")
            && field("method").is_some_and(|own| text(own, self.source).ends_with("_action"))
    }

    /// Keeps `OPEN = %i[index show].freeze`.
    pub(super) fn list(&mut self, name: Node<'_>, own: Node<'_>) {
        let receiver = own.child_by_field_name("receiver");
        let own = receiver.unwrap_or(own);
        if matches!(own.kind(), "array" | "symbol_array" | "string_array") {
            let name = text(name, self.source).to_owned();
            self.lists.insert(name, actions(own, self.source));
        }
    }

    /// Puts each list in the place of its name. An option with a name that
    /// the file does not say has no words: the map does not know its actions.
    pub(super) fn name_lists(&mut self) {
        let options = self.out.macros.iter_mut().flat_map(|own| &mut own.options);
        for (_, all) in options.filter(|(key, _)| matches!(key.as_str(), "only" | "except")) {
            let is_name =
                |word: &str| word.starts_with(|own: char| own.is_uppercase() || own == ':');
            let mut found = Vec::new();
            for word in all.iter() {
                match self.lists.get(word) {
                    Some(list) if !list.is_empty() => found.extend(list.iter().cloned()),
                    None if !is_name(word) => found.push(word.clone()),
                    _ => {
                        found.clear();
                        break;
                    }
                }
            }
            *all = found;
        }
    }
}

/// The actions of `only:`; none when one of them is no fixed text.
fn actions(node: Node<'_>, source: &str) -> Vec<String> {
    let mut cursor = node.walk();
    let mut all = node.named_children(&mut cursor);
    let is_list = matches!(node.kind(), "array" | "symbol_array" | "string_array");
    if is_list && all.any(|own| own.kind() != "comment" && words(own, source).is_empty()) {
        return Vec::new();
    }
    words(node, source)
}

/// The symbols, the fixed texts and the constants of an argument.
fn words(node: Node<'_>, source: &str) -> Vec<String> {
    match node.kind() {
        "array" | "symbol_array" | "string_array" => {
            let mut cursor = node.walk();
            let all = node.named_children(&mut cursor);
            all.flat_map(|item| words(item, source)).collect()
        }
        "splat_argument" => {
            let own = node.named_child(0);
            own.map_or_else(Vec::new, |own| words(own, source))
        }
        "bare_symbol" => vec![text(node, source).to_owned()],
        "constant" | "scope_resolution" => constant_path(node, source).into_iter().collect(),
        "simple_symbol" => symbol_or_text(node, source).into_iter().collect(),
        _ => fixed_text(node, source).into_iter().collect(),
    }
}
