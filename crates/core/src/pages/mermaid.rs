//! The Mermaid pictures of the committed map (09b, "The pictures"): the
//! identifier and the box of a part, the line of a relation, the order of
//! the lines of a picture, and the limit of a picture (D114, D123).

use std::fmt::Write as _;

use ikarita_model::{Kind, Part};

use super::words::{kind_word, outputs};
use crate::levels::LevelLine;

/// The most boxes of the picture of a level (D123).
pub(crate) const BOX_LIMIT: usize = 10;
/// The most lines of the picture of a level (D123).
pub(crate) const LINE_LIMIT: usize = 20;
/// The most boxes in one rank of the picture of a level (D123).
pub(crate) const RANK_LIMIT: usize = 5;
/// The most parts in `uses`, and in `usedBy`, of the picture of the
/// neighbours (D123).
pub(crate) const NEIGHBOUR_LIMIT: usize = 5;

/// The sentence of a level above the limit.
pub(crate) fn level_too_large() -> String {
    format!(
        "This level is too large for a picture on this page. Run `{} open` to see it in the interactive page.",
        ikarita_model::NAME
    )
}

/// The sentence of the neighbours above the limit.
pub(crate) fn too_many_neighbours() -> String {
    format!(
        "This part has too many neighbours for a picture on this page. Run `{} open` to see them in the interactive page.",
        ikarita_model::NAME
    )
}

/// The class of a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    This,
    Outside,
}

/// One box of a picture: the part, the path of its page and its class.
pub(crate) struct PictureBox<'a> {
    pub part: &'a Part,
    pub path: String,
    pub class: Option<Class>,
}

/// The identifier of a part in Mermaid, from the path of its page.
pub(crate) fn identifier(page: &str) -> String {
    let path = page.strip_suffix(".md").unwrap_or(page);
    let mut out = String::with_capacity(path.len() + 8);
    for c in path.chars() {
        match c {
            '-' => out.push('_'),
            '/' => out.push_str("__"),
            '_' => out.push_str("_U"),
            '.' => out.push_str("_D"),
            '~' => out.push_str("_T"),
            '+' => out.push_str("_P"),
            '@' => out.push_str("_A"),
            _ => out.push(c),
        }
    }
    out
}

/// The escape of the text of a label: `#`, its decimal number and `;`.
fn escape_label(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(
            c,
            '"' | '#' | '&' | '<' | '>' | '`' | '\u{0}'..='\u{1f}' | '\u{7f}'
        ) {
            // Writing to a String cannot fail.
            let _ = write!(out, "#{};", u32::from(c));
        } else {
            out.push(c);
        }
    }
    out
}

/// The label of a part, in double quotes, escaped.
pub(crate) fn label(part: &Part) -> String {
    let word = kind_word(part.kind);
    let with_outputs = |text: String| {
        let outputs = outputs(part);
        if outputs.is_empty() {
            text
        } else {
            format!("{text} · {outputs}")
        }
    };
    let text = match part.kind {
        Kind::Crate => with_outputs(format!("{word} {}", super::words::name(part))),
        Kind::Module => format!("{word} {}", part.label),
        Kind::GoPackage => with_outputs(format!("{word} {}", part.label)),
        _ => format!("{word} {}", super::words::name(part)),
    };
    format!("\"{}\"", escape_label(&text))
}

/// The open and the close of the shape of a kind (D29, D98).
const fn shape(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Crate => ("(", ")"),
        Kind::Module => ("[", "]"),
        Kind::GoModule => ("{{", "}}"),
        Kind::GoPackage => ("[[", "]]"),
        Kind::D1 | Kind::R2 | Kind::Kv | Kind::Queue | Kind::DurableObject => ("[(", ")]"),
    }
}

/// The line of one box, with its indent.
fn box_line(item: &PictureBox, indent: &str) -> String {
    let (open, close) = shape(item.part.kind);
    let class = match item.class {
        Some(Class::This) => ":::this",
        Some(Class::Outside) => ":::outside",
        None => "",
    };
    format!(
        "{indent}{}{open}{}{close}{class}",
        identifier(&item.path),
        label(item.part)
    )
}

/// The lines of a picture, in the order of 09b: the boxes outside the
/// `subgraph`, the `subgraph` of the open part with its boxes, the lines
/// of the relations, then the classes. The boxes are sorted here by
/// stable name; the lines come sorted by `from`, then `to`. `path` gives
/// the path of the page of a part of a line.
pub(crate) fn picture(
    mut outside: Vec<PictureBox>,
    subgraph: Option<(PictureBox, Vec<PictureBox>)>,
    lines: &[&LevelLine],
    path: &dyn Fn(&ikarita_model::StableName) -> String,
) -> String {
    let mut out: Vec<String> = vec!["```mermaid".to_owned(), "flowchart TB".to_owned()];
    outside.sort_by(|a, b| a.part.name.cmp(&b.part.name));
    let mut classes: Vec<Class> = outside.iter().filter_map(|item| item.class).collect();
    out.extend(outside.iter().map(|item| box_line(item, "  ")));
    if let Some((open, mut inside)) = subgraph {
        inside.sort_by(|a, b| a.part.name.cmp(&b.part.name));
        out.push(format!(
            "  subgraph {} [{}]",
            identifier(&open.path),
            label(open.part)
        ));
        classes.extend(inside.iter().filter_map(|item| item.class));
        out.extend(inside.iter().map(|item| box_line(item, "    ")));
        out.push("  end".to_owned());
    }
    for line in lines {
        let arrow = if line.exact { "-->" } else { "-.->" };
        out.push(format!(
            "  {} {arrow} {}",
            identifier(&path(&line.from)),
            identifier(&path(&line.to))
        ));
    }
    if classes.contains(&Class::This) {
        out.push("  classDef this stroke-width:3px".to_owned());
    }
    if classes.contains(&Class::Outside) {
        out.push("  classDef outside stroke-dasharray:4 3".to_owned());
    }
    out.push("```".to_owned());
    out.join("\n")
}

#[cfg(test)]
mod tests;
