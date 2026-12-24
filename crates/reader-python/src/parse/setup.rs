use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{arguments, bare, children, fixed_text, line_of, text};

/// The fixed texts of the call `setup(…)` of a `setup.py` (32a).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Setup {
    pub name: Option<String>,
    pub description: Option<(String, u32)>,
    pub requires: Vec<(String, u32)>,
    /// `package_dir={"": "src"}`.
    pub root: Option<String>,
    /// The commands of `console_scripts` and `gui_scripts`.
    pub scripts: Vec<(String, String)>,
}

/// The fixed texts of a list, each with its line.
pub(super) type Texts = Vec<(String, u32)>;

/// The fixed texts of a list or a tuple.
pub(super) fn texts(node: Node<'_>, source: &str) -> Texts {
    let node = bare(node);
    if !matches!(node.kind(), "list" | "tuple" | "set") {
        return Vec::new();
    }
    children(node)
        .into_iter()
        .filter_map(|item| Some((fixed_text(item, source)?, line_of(item))))
        .collect()
}

/// The call; `lists` are the lists of fixed texts that names of the file
/// hold.
pub(super) fn setup(call: Node<'_>, source: &str, lists: &HashMap<String, Texts>) -> Setup {
    let given = arguments(call, source);
    let fixed = |name: &str| {
        let node = given.of(&[name])?;
        Some((fixed_text(node, source)?, line_of(node)))
    };
    let requires = given.of(&["install_requires"]).map(|node| {
        if node.kind() == "identifier" {
            lists.get(text(node, source)).cloned().unwrap_or_default()
        } else {
            texts(node, source)
        }
    });
    let root = given.of(&["package_dir"]).and_then(|node| {
        children(node).into_iter().find_map(|pair| {
            let key = fixed_text(pair.child_by_field_name("key")?, source)?;
            let value = fixed_text(pair.child_by_field_name("value")?, source)?;
            key.is_empty().then_some(value)
        })
    });
    Setup {
        name: fixed("name").map(|(name, _)| name),
        description: fixed("description"),
        requires: requires.unwrap_or_default(),
        root,
        scripts: given
            .of(&["entry_points"])
            .map(|node| scripts(node, source))
            .unwrap_or_default(),
    }
}

/// The name and the target of `shop = shop.cli:main`.
pub(crate) fn script(line: &str) -> Option<(String, String)> {
    let (name, target) = line.split_once('=')?;
    let (name, target) = (name.trim(), target.trim());
    (!name.is_empty()).then(|| (name.to_owned(), target.to_owned()))
}

/// The commands of `entry_points`: a dictionary of lists, or the text of an
/// INI file.
fn scripts(node: Node<'_>, source: &str) -> Vec<(String, String)> {
    let of = |name: &str| matches!(name, "console_scripts" | "gui_scripts");
    if let Some(ini) = fixed_text(node, source) {
        let mut inside = false;
        let lines = ini.lines().map(str::trim).filter(|line| {
            if let Some(name) = line.strip_prefix('[') {
                inside = of(name.trim_end_matches(']').trim());
                return false;
            }
            inside
        });
        return lines.filter_map(script).collect();
    }
    children(node)
        .into_iter()
        .filter_map(|pair| {
            let key = fixed_text(pair.child_by_field_name("key")?, source)?;
            of(&key).then(|| pair.child_by_field_name("value"))?
        })
        .flat_map(|list| texts(list, source))
        .filter_map(|(line, _)| script(&line))
        .collect()
}
