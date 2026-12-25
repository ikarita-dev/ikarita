//! Two forms of valid Ruby that the grammar refuses (27a, "A file with an
//! error"; D893). Without them the reader would lose the code after them.
//! Only a file with an error comes here, and each token keeps its line and
//! its column.
//!
//! - `tag.div id: 1, &`: the block of the method goes on with no name. The
//!   comma and the `&` become spaces: they name nothing.
//! - `def index = render json: x`: a method of one line whose body is a
//!   call with no parentheses. The call gets them: `render(json: x)`.

use tree_sitter::{Node, Parser, Tree};

use super::first_error;

/// The most lines of the body of a method of one line.
const LINES: usize = 40;

/// What can follow a `&` with no name.
const AFTER: [&str; 11] = [
    "end", "rescue", "ensure", "else", "elsif", "when", "in", "then", "do", "and", "or",
];

/// The text in the forms that the grammar knows.
pub(crate) struct Repaired {
    pub text: String,
    /// The places of the added `)` in the text.
    added: Vec<usize>,
}

impl Repaired {
    /// The place in the source of a place in the text.
    pub(crate) fn in_source(&self, at: usize) -> usize {
        at - self.added.iter().filter(|added| **added < at).count()
    }

    fn close(&mut self, at: usize) {
        self.text.insert(at, ')');
        for added in self.added.iter_mut().filter(|added| **added >= at) {
            *added += 1;
        }
        self.added.push(at);
    }
}

/// A tree of the source, or of the source in the forms that the grammar
/// knows when that one parses more of the file.
pub(crate) fn parse(parser: &mut Parser, source: &str) -> Option<(Tree, Option<Repaired>)> {
    let tree = parser.parse(source, None)?;
    let Some(before) = first_error(&tree) else {
        return Some((tree, None));
    };
    let mut own = Repaired {
        text: source.to_owned(),
        added: Vec::new(),
    };
    blocks(&tree, &mut own.text);
    let blank = parser.parse(&own.text, None)?;
    methods(parser, &blank, &mut own);
    if own.text == source {
        return Some((tree, None));
    }
    let again = parser.parse(&own.text, None)?;
    if first_error(&again).is_none_or(|after| after > before) {
        Some((again, Some(own)))
    } else {
        Some((tree, None))
    }
}

/// True for a byte of the code: not of a comment and not of a fixed text.
fn is_code(tree: &Tree, at: usize) -> bool {
    let node = tree.root_node().descendant_for_byte_range(at, at + 1);
    node.is_none_or(|node| {
        !matches!(
            node.kind(),
            "comment" | "string_content" | "heredoc_content" | "escape_sequence" | "uninterpreted"
        )
    })
}

/// Takes away each `, &` with no name: after a comma, `&` is always the
/// block of the call. A name on the next line would be its name.
fn blocks(tree: &Tree, text: &mut String) {
    let found: Vec<(usize, usize)> = text
        .match_indices('&')
        .filter(|(at, _)| ends_the_call(&text[at + 1..]))
        .filter_map(|(at, _)| {
            let comma = text[..at].trim_end().strip_suffix(',')?.len();
            (is_code(tree, at) && is_code(tree, comma)).then_some((comma, at))
        })
        .collect();
    for (comma, at) in found {
        text.replace_range(comma..=comma, " ");
        text.replace_range(at..=at, " ");
    }
}

/// True for the text after a `&` that has no name.
fn ends_the_call(rest: &str) -> bool {
    let mut rest = rest.trim_start();
    while let Some(comment) = rest.strip_prefix('#') {
        rest = comment.split_once('\n').map_or("", |(_, next)| next);
        rest = rest.trim_start();
    }
    let word = rest.split(|c: char| !is_name(c)).next().unwrap_or("");
    // `end:` and `end?` are other names.
    let is_word = !rest[word.len()..].starts_with([':', '?', '!']);
    rest.is_empty() || rest.starts_with(['}', ';']) || (is_word && AFTER.contains(&word))
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Gives the parentheses to the call in the body of a method of one line.
/// The last one first, so that the places before it stay.
fn methods(parser: &mut Parser, tree: &Tree, own: &mut Repaired) {
    let text = &own.text;
    let starts: Vec<usize> = text
        .match_indices("def ")
        .map(|(at, _)| at)
        .filter(|&at| !text[..at].ends_with(is_name) && is_code(tree, at))
        .collect();
    for at in starts.into_iter().rev() {
        let Some(body) = body_of(&own.text[at + 4..]).map(|skip| at + 4 + skip) else {
            continue;
        };
        if let Some((open, close)) = bare_call(parser, &own.text[body..]) {
            own.close(body + close);
            own.text.replace_range(body + open..=body + open, "(");
        }
    }
}

/// The start of the body in `index(a, b = 1) = render ...`; `None` for a
/// method with an `end`.
fn body_of(head: &str) -> Option<usize> {
    let name = head.find(|c: char| !is_name(c) && !matches!(c, '.' | '?' | '!'))?;
    let mut at = name;
    if head[at..].starts_with('(') {
        let mut depth = 0;
        at += head[at..].find(|c| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            depth == 0
        })? + 1;
    }
    let rest = head[at..].trim_start_matches(' ');
    let body = rest.strip_prefix("= ")?.trim_start();
    Some(head.len() - body.len())
}

/// The space before the arguments of the call at the start of the text, and
/// the end of them, when the call has no parentheses.
fn bare_call(parser: &mut Parser, text: &str) -> Option<(usize, usize)> {
    let ends = text.match_indices('\n').map(|(at, _)| at);
    for end in ends.chain([text.len()]).take(LINES) {
        let tree = parser.parse(&text[..end], None)?;
        if tree.root_node().has_error() {
            // The arguments go on in the next line.
            continue;
        }
        let mut node = tree.root_node();
        while node.kind() != "call" {
            node = node.named_child(0).filter(|node| node.start_byte() == 0)?;
        }
        return arguments(node, text);
    }
    None
}

fn arguments(call: Node<'_>, text: &str) -> Option<(usize, usize)> {
    let list = call.child_by_field_name("arguments")?;
    let open = list.start_byte().checked_sub(1)?;
    text[open..]
        .starts_with(' ')
        .then_some((open, list.end_byte()))
}

#[cfg(test)]
mod tests;
