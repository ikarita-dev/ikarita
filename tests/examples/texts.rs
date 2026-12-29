//! The fixed texts of `notLookedFor` (09c, "What the map did not look
//! for"): each reader and the core give their list, each text of a list
//! is safe as markdown, and each text of the map of an example is in a
//! list.

use ikarita_model::Map;

/// Each fixed text of each reader and of the core.
pub fn all_texts() -> Vec<String> {
    let mut texts = ikarita_core::not_looked_for_texts();
    texts.extend(ikarita_reader_rust::not_looked_for_texts());
    texts.extend(ikarita_reader_go::not_looked_for_texts());
    texts.extend(ikarita_reader_wrangler::not_looked_for_texts());
    texts.extend(ikarita_reader_js::not_looked_for_texts());
    texts.extend(ikarita_reader_ruby::not_looked_for_texts());
    texts.extend(ikarita_reader_php::not_looked_for_texts());
    texts.extend(ikarita_reader_python::not_looked_for_texts());
    texts.sort();
    texts.dedup();
    texts
}

/// True when the text is safe as plain markdown: it has no `*`, backtick,
/// `[`, `]`, `<`, `>`, `\`, `~`, `#` or `|`, no `_` at the start or at
/// the end of a word, and no text of the form `:word:`.
pub fn is_safe(text: &str) -> bool {
    let bad_char = text.contains(['*', '`', '[', ']', '<', '>', '\\', '~', '#', '|']);
    let bad_underscore = text
        .split(char::is_whitespace)
        .any(|word| word.starts_with('_') || word.ends_with('_'));
    let pieces: Vec<&str> = text.split(':').collect();
    let inner = pieces.get(1..pieces.len().saturating_sub(1)).unwrap_or(&[]);
    let emoji = inner.iter().any(|word| {
        !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    });
    !(bad_char || bad_underscore || emoji)
}

/// True for a text with the name of a table in it (39d): the only name of
/// the code that a text of `notLookedFor` has.
fn is_of_a_table(text: &str) -> bool {
    let name = text
        .strip_prefix("the table ")
        .and_then(|rest| rest.strip_suffix(", which no CREATE TABLE of the repository makes"));
    name.is_some_and(|name| {
        name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && is_safe(name)
    })
}

/// Each text of `notLookedFor` of the map that is in no list.
pub fn not_listed(map: &Map) -> Vec<String> {
    let all = all_texts();
    map.not_looked_for
        .iter()
        .filter(|entry| !all.contains(&entry.text) && !is_of_a_table(&entry.text))
        .map(|entry| format!("the text of notLookedFor {:?} is in no list", entry.text))
        .collect()
}

#[test]
fn each_fixed_text_is_safe_as_markdown() {
    let all = all_texts();
    // The general entries, and one text over the limit for each pattern.
    assert!(
        all.iter()
            .any(|text| text == "calls over the network with no fixed address or path in the code")
    );
    for pattern in [
        "axum-route",
        "askama-template",
        "chi-route",
        "cobra-command",
    ] {
        let text = format!("entries of {pattern} over the limit of the map");
        assert!(all.contains(&text), "{text}");
    }
    let unsafe_texts: Vec<&String> = all.iter().filter(|text| !is_safe(text)).collect();
    assert!(unsafe_texts.is_empty(), "{unsafe_texts:?}");
}

#[test]
fn the_check_finds_a_text_that_is_not_safe() {
    for text in ["a *b*", "a :tada: b", "_a b", "a `b`", "a [b]"] {
        assert!(!is_safe(text), "{text}");
    }
    assert!(is_safe("ok: a, b"));
    assert!(is_safe("net/http routes on a mux"));
}

#[test]
fn only_a_safe_name_of_a_table_can_be_in_a_text() {
    let of = |name| {
        is_of_a_table(&format!(
            "the table {name}, which no CREATE TABLE of the repository makes"
        ))
    };
    assert!(of("plant_visits"));
    for name in ["_visits", "visits_", "a b", "a*b"] {
        assert!(!of(name), "{name}");
    }
    assert!(!is_of_a_table("the table visits"));
}

/// The texts of a code file that the map reads only in part (29a, D985):
/// such a file can hide parts, so the core of the tool must know each one.
#[test]
fn the_texts_of_a_file_read_in_part_are_known() {
    let partly: Vec<String> = all_texts()
        .into_iter()
        .filter(|text| ikarita::description_file::is_partly(text))
        .collect();
    assert_eq!(
        partly,
        [
            "JavaScript and TypeScript files that the map reads only in part",
            "PHP files that the map reads only in part",
            "Python files that the map reads only in part",
            "Ruby files that the map reads only in part",
            "files too large or too deeply nested to read",
            "files with a syntax error",
        ]
    );
}
