//! The fixed words of a call that name a table, a relation or a class; no other text of the code (35a).

use tree_sitter::Node;

use super::Asks;
use crate::parse::{fixed_text, text};

/// The most words of one call, their most letters and their levels.
const WORDS: usize = 32;
const LETTERS: usize = 100;
const LEVELS: usize = 4;
/// The calls whose words name a table, a relation or a class.
const WITH_WORDS: [&str; 47] = [
    "addassociations",
    "app",
    "belongsto",
    "belongstomany",
    "contain",
    "fetchtable",
    "find",
    "get",
    "getassociation",
    "has",
    "hasmany",
    "hasmanythrough",
    "hasone",
    "hasonethrough",
    "innerjoinwith",
    "join",
    "leftjoin",
    "leftjoinwith",
    "load",
    "loadcount",
    "loadmissing",
    "loadmodel",
    "make",
    "matching",
    "morphedbymany",
    "morphmany",
    "morphone",
    "morphtomany",
    "newentities",
    "newentity",
    "notmatching",
    "orwherehas",
    "paginate",
    "patchentities",
    "patchentity",
    "resolve",
    "rightjoin",
    "save",
    "savemany",
    "savemanyorfail",
    "saveorfail",
    "scopes",
    "settable",
    "table",
    "wheredoesnthave",
    "wherehas",
    "with",
];
const WITH_COUNT: &str = "withcount";

impl Asks<'_, '_, '_> {
    pub(super) fn words_of(&self, method: &str, call: Node<'_>) -> Vec<String> {
        let mut words = Vec::new();
        if WITH_WORDS.binary_search(&method).is_err() && method != WITH_COUNT {
            return words;
        }
        let Some(list) = call.child_by_field_name("arguments") else {
            return words;
        };
        let mut cursor = list.walk();
        for argument in list.named_children(&mut cursor) {
            let count = u32::try_from(argument.named_child_count()).unwrap_or(0);
            let Some(value) = count.checked_sub(1).and_then(|at| argument.named_child(at)) else {
                continue;
            };
            let name = argument.child_by_field_name("name");
            let name = name.map_or("", |name| text(name, self.seen.source));
            self.words(value, name, 0, &mut words);
            // A name that is not fixed is not the same as no name.
            if words.is_empty() {
                words.push(String::new());
            }
        }
        words
    }

    /// The fixed words of a value: a text, `X::class`, and each key and
    /// each text of an array, with a point between the levels.
    fn words(&self, node: Node<'_>, above: &str, level: usize, words: &mut Vec<String>) {
        if words.len() >= WORDS || level > LEVELS {
            return;
        }
        let source = self.seen.source;
        let join = |word: &str| match above {
            "" => word.to_owned(),
            above => format!("{above}.{word}"),
        };
        match node.kind() {
            "string" | "encapsed_string" => {
                if let Some(word) = fixed_text(node, source).filter(|word| word.len() <= LETTERS) {
                    words.push(join(&word));
                }
            }
            "class_constant_access_expression" => {
                let is_class = node.named_child(1).map(|word| text(word, source)) == Some("class");
                let class = node.named_child(0).filter(|_| is_class);
                if let Some(class) = class.and_then(|class| self.class(class)) {
                    words.push(join(&class));
                }
            }
            "array_creation_expression" => {
                let mut cursor = node.walk();
                for item in node.named_children(&mut cursor) {
                    match (item.named_child(0), item.named_child(1)) {
                        (Some(value), None) => self.words(value, above, level + 1, words),
                        (Some(key), Some(value)) => {
                            let key = fixed_text(key, source).unwrap_or_default();
                            if !key.is_empty() && key.len() <= LETTERS && words.len() < WORDS {
                                let key = join(&key);
                                words.push(key.clone());
                                self.words(value, &key, level + 1, words);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}
