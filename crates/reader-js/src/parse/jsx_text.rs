//! An `&` alone in the text of JSX: `Save & Close` (19a, D1110). JSX takes it for a sign of the text, but the grammar wants an entity such as `&amp;` and gives an error. So the reader parses the text with a space in place of the `&`.

use tree_sitter::Tree;

/// The place of each `&` that is alone and begins no entity. Most of them
/// can be in code or in a string: `is_text` says which are in JSX text.
pub(super) fn ands(source: &str) -> Vec<usize> {
    let bytes = source.as_bytes();
    let places = source.match_indices('&').map(|(at, _)| at);
    places
        .filter(|at| {
            let before = at.checked_sub(1).map(|at| bytes[at]);
            let after = bytes.get(at + 1);
            before != Some(b'&')
                && !matches!(after, Some(b'&' | b'='))
                && !is_entity(&bytes[at + 1..])
        })
        .collect()
}

/// True when the text after an `&` makes it an entity: `amp;`, `#38;`,
/// `#x26;`.
fn is_entity(after: &[u8]) -> bool {
    let name = after.strip_prefix(b"#").unwrap_or(after);
    let end = name
        .iter()
        .take(32)
        .position(|own| !own.is_ascii_alphanumeric());
    end.is_some_and(|end| end > 0 && name[end] == b';')
}

/// True when the tree of the changed text has JSX text at the place, in an
/// element with no error: its two tags are there.
pub(super) fn is_text(tree: &Tree, at: usize) -> bool {
    let node = tree.root_node().descendant_for_byte_range(at, at + 1);
    node.filter(|node| node.kind() == "jsx_text")
        .and_then(|node| node.parent())
        .is_some_and(|element| element.kind() == "jsx_element" && !element.has_error())
}

/// The text with this sign in place of each `&` at the places.
pub(super) fn with(source: &str, ands: &[usize], sign: char) -> String {
    let mut text = String::with_capacity(source.len());
    let mut from = 0;
    for at in ands {
        text.push_str(&source[from..*at]);
        text.push(sign);
        from = at + 1;
    }
    text.push_str(&source[from..]);
    text
}
