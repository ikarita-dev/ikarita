use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{children, text};

/// The description that a docstring holds, with its lines (32b, D618).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Doc {
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
}

/// The docstring of a module, a class or a function: the first statement of
/// its body, when it is a string literal with no `f` and no `b`.
pub(crate) fn docstring<'t>(body: Node<'t>, source: &str) -> Option<Node<'t>> {
    let first = *children(body).first()?;
    if first.kind() != "expression_statement" {
        return None;
    }
    let statement = children(first);
    let [value] = statement.as_slice() else {
        return None;
    };
    let parts = match value.kind() {
        "string" => vec![*value],
        "concatenated_string" => children(*value),
        _ => return None,
    };
    let plain = parts.iter().all(|part| {
        part.kind() == "string"
            && part.child(0).is_some_and(|start| {
                !text(start, source)
                    .to_ascii_lowercase()
                    .contains(['f', 'b', 't'])
            })
    });
    plain.then_some(*value)
}

/// The text of a docstring as Python cleans it (`inspect.cleandoc`): the
/// lines after the first lose the spaces that all of them start with.
fn clean(node: Node<'_>, source: &str) -> String {
    let mut raw = String::new();
    let parts = if node.kind() == "string" {
        vec![node]
    } else {
        children(node)
    };
    for part in parts {
        let mut cursor = part.walk();
        for child in part.children(&mut cursor) {
            if child.kind() == "string_content" {
                raw.push_str(text(child, source));
            }
        }
    }
    let raw = raw
        .replace("\\\n", "")
        .replace("\\\"", "\"")
        .replace("\\'", "'")
        .replace('\t', "        ");
    let indent = raw
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    for (at, line) in raw.lines().enumerate() {
        let line = if at == 0 {
            line.trim_start()
        } else {
            line.get(indent..).unwrap_or("")
        };
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.trim().to_owned()
}

/// True for a line that starts a section of a known form, or code: the
/// description ends before it.
fn ends(line: &str, next: Option<&str>) -> bool {
    const SECTIONS: [&str; 15] = [
        "Args:",
        "Arguments:",
        "Parameters:",
        "Returns:",
        "Return:",
        "Yields:",
        "Raises:",
        "Attributes:",
        "Example:",
        "Examples:",
        "Usage:",
        "Note:",
        "Notes:",
        "Todo:",
        "TODO:",
    ];
    let line = line.trim();
    SECTIONS.contains(&line)
        || line.starts_with(">>>")
        || line.starts_with("```")
        || line.starts_with(".. ")
        || (line.starts_with(':') && line[1..].contains(':') && !line.contains(":`"))
        || next.is_some_and(|next| is_rule(next) && !line.is_empty())
}

/// A line of `=`, `-` or `~`, as below a title.
fn is_rule(line: &str) -> bool {
    let line = line.trim();
    line.len() >= 3
        && line
            .chars()
            .all(|c| matches!(c, '=' | '-' | '~' | '*' | '#' | '^'))
}

/// The text without the roles of Sphinx: `` :class:`Order` `` is `Order`.
fn without_roles(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(":`") {
        let start = rest[..at]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, ':' | '_' | '-')))
            .map_or(0, |space| space + 1);
        if !rest[start..=at].starts_with(':') {
            out.push_str(&rest[..at + 2]);
            rest = &rest[at + 2..];
            continue;
        }
        out.push_str(&rest[..start]);
        rest = &rest[at + 2..];
        let end = rest.find('`').unwrap_or(rest.len());
        let name = rest[..end].trim_start_matches('~');
        let name = name.split(" <").next().unwrap_or(name);
        out.push_str(name.rsplit('.').next().unwrap_or(name));
        rest = rest.get(end + 1..).unwrap_or("");
    }
    out.push_str(rest);
    out
}

/// The description of a docstring; `None` for an empty text and a licence.
/// The caller takes away a text that only repeats a name.
pub(super) fn doc(node: Node<'_>, source: &str) -> Option<Doc> {
    let text = clean(node, source);
    let lines: Vec<&str> = text.lines().collect();
    // A title with a line below it goes (step 4 of 32b).
    let mut start = 0;
    if lines.first().is_some_and(|line| is_rule(line)) {
        start = 1;
    }
    if lines.get(start + 1).is_some_and(|line| is_rule(line)) {
        start += 2;
    }
    let mut kept: Vec<&str> = Vec::new();
    for at in start..lines.len() {
        if ends(lines[at], lines.get(at + 1).copied()) {
            break;
        }
        kept.push(lines[at]);
    }
    let text = without_roles(kept.join("\n").trim());
    let first = text.split("\n\n").next().unwrap_or("").to_lowercase();
    let licence = ["copyright", "spdx", "licensed under", "licensed to"]
        .iter()
        .any(|word| first.contains(word));
    if text.is_empty() || licence {
        return None;
    }
    let line = |row: usize| u32::try_from(row).map_or(u32::MAX, |row| row.saturating_add(1));
    Some(Doc {
        text,
        first_line: line(node.start_position().row),
        last_line: line(node.end_position().row),
    })
}
