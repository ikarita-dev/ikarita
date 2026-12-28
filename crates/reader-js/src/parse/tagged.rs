//! A template with a type before it: `` prisma.$queryRaw<Room[]>`SELECT …` `` (19a, D1109). The grammar of TypeScript does not know this form: it gives an error, or two comparisons with no error. So the reader parses the text with spaces in place of the type.

use std::ops::Range;

use tree_sitter::Tree;

/// Each `<…>` directly before a template, in the order of the text. One can
/// be a wrong guess, for example in a comment or at the end of a template with
/// HTML: `is_of_a_template` says so.
pub(super) fn types(source: &str) -> Vec<Range<usize>> {
    let bytes = source.as_bytes();
    let mut found: Vec<Range<usize>> = Vec::new();
    let mut open = Vec::new();
    for (at, byte) in bytes.iter().enumerate() {
        match byte {
            b'<' if at > 0 && is_name_end(bytes[at - 1]) => open.push(at),
            // The arrow of a function type closes nothing.
            b'>' if at > 0 && bytes[at - 1] != b'=' => {
                let Some(start) = open.pop() else { continue };
                let after = bytes[at + 1..]
                    .iter()
                    .find(|own| !own.is_ascii_whitespace());
                // Not one that holds another one: they must not overlap.
                let is_apart = found.last().is_none_or(|own| own.end <= start);
                if after == Some(&b'`') && is_apart {
                    found.push(start..at + 1);
                }
            }
            _ => {}
        }
    }
    found
}

/// True for the last byte of what a type can follow: `query`, `styled(Box)`,
/// `all["x"]`.
fn is_name_end(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$' | b')' | b']') || !byte.is_ascii()
}

/// The text with spaces in place of these ranges: each other byte and each
/// line stays at its place.
pub(super) fn without(source: &str, types: &[Range<usize>]) -> String {
    let mut text = String::with_capacity(source.len());
    let mut from = 0;
    for own in types {
        text.push_str(&source[from..own.start]);
        let bytes = source[own.clone()].bytes();
        text.extend(bytes.map(|byte| if byte == b'\n' { '\n' } else { ' ' }));
        from = own.end;
    }
    text.push_str(&source[from..]);
    text
}

/// True when the tree of the text without the types has a call with a
/// template around the range: then it was a type, and not a part of a text,
/// of a comment or of JSX.
pub(super) fn is_of_a_template(tree: &Tree, own: &Range<usize>) -> bool {
    let node = tree
        .root_node()
        .descendant_for_byte_range(own.start, own.end);
    node.filter(|node| node.kind() == "call_expression")
        .and_then(|node| {
            let function = node.child_by_field_name("function")?;
            Some((function, node.child_by_field_name("arguments")?))
        })
        .is_some_and(|(function, text)| {
            function.end_byte() == own.start
                && text.kind() == "template_string"
                && text.start_byte() >= own.end
        })
}
