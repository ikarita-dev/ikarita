use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::names::Names;
use super::path::{FilePath, Paths, list};
use super::{bare, children, fixed_text, line_of};

/// One setting of Django that the reader uses (32b, 32c), with its fixed
/// texts and paths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Setting {
    pub name: String,
    /// The fixed texts of the value, each with its line.
    pub texts: Vec<(String, u32)>,
    pub paths: Vec<FilePath>,
}

const NAMES: [&str; 9] = [
    "INSTALLED_APPS",
    "MIDDLEWARE",
    "AUTHENTICATION_BACKENDS",
    "AUTH_USER_MODEL",
    "ROOT_URLCONF",
    "STATIC_URL",
    "STATICFILES_DIRS",
    "REST_FRAMEWORK",
    "TEMPLATES",
];

/// The most texts of one setting.
const TEXTS: usize = 2_000;

pub(super) fn setting(
    name: &str,
    value: Node<'_>,
    source: &str,
    names: &Names,
    paths: &Paths,
) -> Option<Setting> {
    if !NAMES.contains(&name) {
        return None;
    }
    let mut setting = Setting {
        name: name.to_owned(),
        texts: Vec::new(),
        paths: Vec::new(),
    };
    if name == "STATICFILES_DIRS" {
        setting.paths = list(value, source, names, paths);
        return Some(setting);
    }
    // The folders of `DIRS` of each engine.
    if name == "TEMPLATES" {
        let engines = children(bare(value)).into_iter().flat_map(children);
        setting.paths = engines
            .filter(|pair| {
                let key = pair.child_by_field_name("key");
                key.and_then(|key| fixed_text(key, source)).as_deref() == Some("DIRS")
            })
            .filter_map(|pair| pair.child_by_field_name("value"))
            .flat_map(|value| list(value, source, names, paths))
            .collect();
        return Some(setting);
    }
    let mut todo = vec![bare(value)];
    while let Some(node) = todo.pop() {
        if setting.texts.len() >= TEXTS {
            break;
        }
        if let Some(fixed) = fixed_text(node, source) {
            setting.texts.push((fixed, line_of(node)));
            continue;
        }
        match node.kind() {
            "list" | "tuple" | "binary_operator" | "dictionary" | "list_splat" => {
                todo.extend(children(node).into_iter().map(bare));
            }
            // Of a dictionary, only the classes that it names.
            "pair" => {
                let key = node
                    .child_by_field_name("key")
                    .and_then(|key| fixed_text(key, source));
                let classes = key.is_some_and(|key| {
                    key.starts_with("DEFAULT_")
                        && (key.ends_with("_CLASSES") || key.ends_with("_CLASS"))
                });
                if classes && let Some(value) = node.child_by_field_name("value") {
                    todo.push(bare(value));
                }
            }
            _ => {}
        }
    }
    setting.texts.sort_by_key(|(_, line)| *line);
    Some(setting)
}
