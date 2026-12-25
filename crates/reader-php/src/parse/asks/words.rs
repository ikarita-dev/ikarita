//! The fixed words of a call that name a table, a relation or a class; no other text of the code (35a).

use tree_sitter::Node;

use super::Asks;
use super::joins::Part;
use crate::parse::eval::Members;
use crate::parse::{fixed_text, text};

/// The most words of one call, their most letters and their levels.
const WORDS: usize = 32;
const LETTERS: usize = 100;
const LEVELS: usize = 4;
/// The calls whose words name a table, a relation or a class.
const WITH_WORDS: [&str; 44] = [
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
/// The calls whose list of names can stand in a variable.
const LISTS: [&str; 12] = [
    "contain",
    "find",
    "get",
    "innerjoinwith",
    "leftjoinwith",
    "load",
    "loadcount",
    "loadmissing",
    "matching",
    "notmatching",
    "with",
    WITH_COUNT,
];

/// The fixed name of the table of a model, or of the default table of a
/// controller.
pub(in crate::parse) fn table(members: &Members<'_>, source: &str) -> Option<String> {
    let names = ["$table", "$_table", "$defaultTable"];
    let value = names.iter().find_map(|name| members.get(*name))?;
    fixed_text(*value, source)
}

impl Asks<'_, '_, '_> {
    pub(super) fn words_of(&self, method: &str, call: Node<'_>) -> Vec<String> {
        let mut words = Vec::new();
        if method == "statement" {
            // `SET …` of a connection names no table.
            let value = super::first(call).map(|value| text(value, self.seen.source));
            let value = value
                .unwrap_or_default()
                .trim_start_matches(['\'', '"', ' ']);
            let is_set = value
                .get(..4)
                .is_some_and(|word| word.eq_ignore_ascii_case("set "));
            return is_set.then(|| "set".to_owned()).into_iter().collect();
        }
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
            let named = if value.kind() == "variable_name" && LISTS.contains(&method) {
                self.parts(value)
            } else {
                Vec::new()
            };
            for part in named {
                self.words_of_part(part, name, &mut words);
            }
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

    /// `$contain = ['Members']; … ->contain($contain)`.
    fn words_of_part(&self, part: Part, above: &str, words: &mut Vec<String>) {
        let value = self.value_of(part);
        let is_list = |value: &Node<'_>| value.kind() == "array_creation_expression";
        let Some(value) = value.filter(|value| part.item || is_list(value)) else {
            return;
        };
        let key = self.key_of(part);
        let key = key.and_then(|key| fixed_text(key, self.seen.source));
        let above = match (key, above) {
            (None, above) => above.to_owned(),
            (Some(key), above) => {
                let key = if above.is_empty() {
                    key
                } else {
                    format!("{above}.{key}")
                };
                if key.len() <= LETTERS && words.len() < WORDS {
                    words.push(key.clone());
                }
                key
            }
        };
        self.words(value, &above, 1, words);
    }
}
