//! What each method of a file does, for the path of a request (33h): the
//! chains of calls (`Repair.finished.find`), what each name holds, and the
//! macros of a class (`before_action :set_repair`). Nothing runs.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Tree};

use super::chain::{Chain, Root, chain, value};
use super::constant::constant_path;
use super::{line_of, text};

/// The deepest node, and the most items of one file.
const DEPTH: usize = 400;
const ITEMS: usize = 20_000;

/// One method, or the code of a class in no method (its name has no text).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Member {
    /// `finish!`; `self.search` for a method of the class and for a scope.
    pub name: String,
    pub nesting: u32,
    pub first: u32,
    pub last: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<String>,
    /// What a name holds: `@repair`, `repair`, and a parameter of a block.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sets: Vec<(String, Chain)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chains: Vec<Chain>,
    /// The value that the method gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Chain>,
    /// True for a scope of a model: it gives many records.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scope: bool,
}

/// One call with no receiver in the code of a class.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Macro {
    pub name: String,
    /// The symbols, the fixed texts and the constants.
    pub args: Vec<String>,
    pub options: Vec<(String, Vec<String>)>,
    pub nesting: u32,
    /// The method of the class that has the call: a class gives its options
    /// (`**` is the key of the ones that the call passes on).
    pub within: Option<String>,
}

impl Macro {
    pub(crate) fn option(&self, key: &str) -> Option<&[String]> {
        let mut own = self.options.iter();
        own.find(|(name, _)| name == key)
            .map(|(_, values)| values.as_slice())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Inside {
    pub members: Vec<Member>,
    pub macros: Vec<Macro>,
    pub nestings: Vec<Vec<String>>,
}

/// The place of the walk.
#[derive(Clone, Copy)]
struct At {
    member: usize,
    nesting: u32,
    /// In `class << self` and in `class_methods do`.
    of_class: bool,
    /// In a method.
    method: bool,
    depth: usize,
}

mod blocks;
mod macros;

struct Walk<'s> {
    source: &'s str,
    out: Inside,
    items: usize,
    /// `OPEN = %i[index]`: the lists with a name.
    lists: HashMap<String, Vec<String>>,
    /// The options of the `with_options` around a call.
    around: Vec<(String, Vec<String>)>,
}

/// What the methods of a tree do.
pub(super) fn inside(tree: &Tree, source: &str) -> Inside {
    let mut walk = Walk {
        source,
        out: Inside {
            members: vec![Member::default()],
            macros: Vec::new(),
            nestings: vec![Vec::new()],
        },
        items: 0,
        lists: HashMap::new(),
        around: Vec::new(),
    };
    let at = At {
        member: 0,
        nesting: 0,
        of_class: false,
        method: false,
        depth: 0,
    };
    walk.visit(tree.root_node(), at);
    walk.name_lists();
    let mut out = walk.out;
    for member in &mut out.members {
        let mut seen = HashSet::new();
        member.chains.retain(|chain| seen.insert(chain.clone()));
    }
    out
}

impl Walk<'_> {
    fn children(&mut self, node: Node<'_>, at: At) {
        let mut cursor = node.walk();
        let all: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
        for child in all {
            self.visit(child, at);
        }
    }

    fn field(&mut self, node: Node<'_>, field: &str, at: At) {
        if let Some(child) = node.child_by_field_name(field) {
            self.visit(child, at);
        }
    }

    fn visit(&mut self, node: Node<'_>, above: At) {
        let at = At {
            depth: above.depth + 1,
            ..above
        };
        if at.depth > DEPTH || self.items > ITEMS {
            return;
        }
        match node.kind() {
            "class" | "module" => self.class(node, at),
            "singleton_class" => {
                let at = At {
                    of_class: true,
                    ..at
                };
                self.field(node, "body", at);
            }
            "method" | "singleton_method" => self.method(node, at),
            "call" | "element_reference" => self.call(node, at),
            "assignment" | "operator_assignment" => {
                if let (Some(left), Some(right)) = (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ) {
                    if matches!(left.kind(), "identifier" | "instance_variable") {
                        let name = text(left, self.source).to_owned();
                        let held = value(right, self.source);
                        self.hold(at, name, held);
                    } else if left.kind() == "constant" {
                        self.list(left, right);
                        self.visit(left, at);
                    } else if left.kind() != "left_assignment_list" {
                        self.visit(left, at);
                    }
                    self.visit(right, at);
                }
            }
            "identifier" => {
                self.bare(node, at);
                self.chain(at, chain(node, self.source));
            }
            // `super` with no arguments is no call.
            "instance_variable" | "constant" | "scope_resolution" | "super" => {
                self.chain(at, chain(node, self.source));
            }
            "pair" => self.field(node, "value", at),
            "block_parameters" | "method_parameters" | "lambda_parameters" | "comment" => {}
            _ => self.children(node, at),
        }
    }

    fn chain(&mut self, at: At, chain: Option<Chain>) {
        if let Some(chain) = chain {
            self.items += 1;
            self.out.members[at.member].chains.push(chain);
        }
    }

    fn hold(&mut self, at: At, name: String, held: Option<Chain>) {
        self.items += 1;
        // A name with a value that says nothing is still a name of its own.
        let held = held.unwrap_or(Chain {
            root: Root::Other,
            links: Vec::new(),
        });
        self.out.members[at.member].sets.push((name, held));
    }

    fn class(&mut self, node: Node<'_>, at: At) {
        let name = node.child_by_field_name("name");
        let Some(name) = name.and_then(|name| constant_path(name, self.source)) else {
            return;
        };
        let mut nesting = self.out.nestings[at.nesting as usize].clone();
        // The concerns of Rails give these methods to the class itself.
        let of_class = name == "ClassMethods";
        let full = match (name.strip_prefix("::"), nesting.first()) {
            (Some(top), _) => top.to_owned(),
            (None, Some(outer)) => format!("{outer}::{name}"),
            (None, None) => name,
        };
        nesting.insert(0, full);
        let nesting = self.nesting(nesting);
        let member = self.member(Member {
            nesting,
            first: line_of(node),
            last: last_of(node),
            ..Member::default()
        });
        let at = At {
            member,
            nesting,
            of_class,
            method: false,
            ..at
        };
        self.field(node, "body", at);
    }

    fn nesting(&mut self, nesting: Vec<String>) -> u32 {
        self.out.nestings.push(nesting);
        u32::try_from(self.out.nestings.len() - 1).unwrap_or(0)
    }

    fn member(&mut self, member: Member) -> usize {
        self.items += 1;
        self.out.members.push(member);
        self.out.members.len() - 1
    }

    fn method(&mut self, node: Node<'_>, at: At) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let name = text(name, self.source);
        let of_class = at.of_class || node.kind() == "singleton_method";
        let body = node.child_by_field_name("body");
        let member = self.member(Member {
            name: if of_class {
                format!("self.{name}")
            } else {
                name.to_owned()
            },
            nesting: at.nesting,
            first: line_of(node),
            last: last_of(node),
            params: node
                .child_by_field_name("parameters")
                .map(|params| names(params, self.source))
                .unwrap_or_default(),
            result: body.and_then(|body| value(body, self.source)),
            ..Member::default()
        });
        if let Some(body) = body {
            let at = At {
                member,
                method: true,
                ..at
            };
            self.visit(body, at);
        }
    }

    fn call(&mut self, node: Node<'_>, at: At) {
        let mut current = node;
        let is_plain = node.kind() == "call" && node.child_by_field_name("receiver").is_none();
        if (is_plain || self.is_of_base(node, at)) && self.is_macro(node, at) {
            return;
        }
        self.chain(at, chain(node, self.source));
        // The arguments and the blocks of each call of the chain.
        loop {
            let receiver = match current.kind() {
                "call" => {
                    self.field(current, "arguments", at);
                    self.block(current, at);
                    current.child_by_field_name("receiver")
                }
                "element_reference" => {
                    let object = current.child_by_field_name("object");
                    let mut cursor = current.walk();
                    let all: Vec<Node<'_>> = current.named_children(&mut cursor).collect();
                    for child in all.into_iter().filter(|child| Some(*child) != object) {
                        self.visit(child, at);
                    }
                    object
                }
                "identifier" | "instance_variable" | "constant" | "scope_resolution" | "super" => {
                    return;
                }
                _ => return self.visit(current, at),
            };
            match receiver {
                Some(next) => current = next,
                None => return,
            }
        }
    }
}

fn last_of(node: Node<'_>) -> u32 {
    u32::try_from(node.end_position().row).map_or(u32::MAX, |row| row.saturating_add(1))
}

/// The names of the parameters.
fn names(params: Node<'_>, source: &str) -> Vec<String> {
    let mut cursor = params.walk();
    let all = params.named_children(&mut cursor);
    all.filter_map(|param| match param.kind() {
        "identifier" => Some(param),
        _ => param.child_by_field_name("name"),
    })
    .map(|name| text(name, source).to_owned())
    .collect()
}
