//! The parts of a `Cargo.toml` where the name can be (16a): the names of
//! crates (the key `name` of a target, the key or the `package` of a
//! dependency, the crate of `[profile.<name>.package.<crate>]`) and the
//! values of `repository` and `homepage`.
//!
//! A `Cargo.toml` of the workspace writes each key on its own line, so the
//! task reads it line by line and remembers the table of each line. An
//! allowed value ends at its closing quote: a comment after it is scanned.

use std::ops::Range;

/// The byte spans of the text of a `Cargo.toml` where the name can be.
pub fn allowed_spans(text: &str) -> Vec<Range<usize>> {
    let mut table = String::new();
    let mut spans = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let line_spans = allowed_in_line(line.trim_end_matches(['\n', '\r']), &mut table);
        spans.extend(
            line_spans
                .into_iter()
                .map(|span| span.start + offset..span.end + offset),
        );
        offset += line.len();
    }
    spans
}

/// The spans of one line; `table` is the table of the lines before it.
fn allowed_in_line(line: &str, table: &mut String) -> Vec<Range<usize>> {
    let code = &line[..comment_start(line)];
    if code.trim_start().starts_with('[') {
        return header(code, table);
    }
    let Some(eq) = code.find('=').filter(|eq| !in_quotes(code, *eq)) else {
        return Vec::new();
    };
    let key_text = &code[..eq];
    let key = unquote(key_text.trim());
    let key_start = key_text.len() - key_text.trim_start().len();
    let key_span = key_start..key_start + key_text.trim().len();
    let value = string_value(code, eq + 1);
    let mut spans = Vec::new();
    let table = table.as_str();
    if matches!(table, "package" | "lib" | "bin") && key == "name" {
        spans.extend(value.clone());
    }
    if matches!(table, "package" | "workspace.package") && matches!(key, "repository" | "homepage")
    {
        spans.extend(value.clone());
    }
    if is_dependency_table(table) {
        spans.push(key_span);
        spans.extend(package_value(code, eq + 1));
    }
    if dependency_name(table).is_some() && key == "package" {
        spans.extend(value);
    }
    spans
}

/// A header `[table]` or `[[table]]`: remembers the table, and allows the
/// name of a crate in `[dependencies.<crate>]` and
/// `[profile.<name>.package.<crate>]`.
fn header(code: &str, table: &mut String) -> Vec<Range<usize>> {
    let inner = code
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim();
    *table = inner.to_owned();
    let Some(name) = dependency_name(inner).or_else(|| profile_crate(inner)) else {
        return Vec::new();
    };
    // `inner` is a part of `code`, and the name is at its end.
    let inner_start = code.find(inner).unwrap_or(0);
    let name_start = inner_start + inner.rfind(name).unwrap_or(0);
    std::iter::once(name_start..name_start + name.len()).collect()
}

fn is_dependency_table(table: &str) -> bool {
    ["dependencies", "dev-dependencies", "build-dependencies"]
        .iter()
        .any(|kind| table == *kind || table.ends_with(&format!(".{kind}")))
}

/// The crate of a table `profile.<name>.package.<crate>`.
fn profile_crate(table: &str) -> Option<&str> {
    let (parent, name) = table.rsplit_once('.')?;
    let profile = parent.strip_prefix("profile.")?.strip_suffix(".package")?;
    (!profile.contains('.')).then(|| unquote(name))
}

/// The name of the crate of a table `<dependencies>.<crate>`.
fn dependency_name(table: &str) -> Option<&str> {
    let (parent, name) = table.rsplit_once('.')?;
    is_dependency_table(parent).then(|| unquote(name))
}

fn unquote(text: &str) -> &str {
    text.trim_matches(|c| c == '"' || c == '\'')
}

/// The byte index where the comment of `line` starts, or its length.
fn comment_start(line: &str) -> usize {
    let mut quote: Option<char> = None;
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, '#') => return at,
            (None, '"' | '\'') => quote = Some(c),
            (Some(open), _) if c == open => quote = None,
            _ => {}
        }
    }
    line.len()
}

/// Whether byte `at` of `line` is inside a string.
fn in_quotes(line: &str, at: usize) -> bool {
    let mut quote: Option<char> = None;
    for c in line[..at].chars() {
        match quote {
            None if c == '"' || c == '\'' => quote = Some(c),
            Some(open) if c == open => quote = None,
            _ => {}
        }
    }
    quote.is_some()
}

/// The span of a string value that starts after byte `from` (after `=`),
/// from its opening quote to its closing quote.
fn string_value(code: &str, from: usize) -> Option<Range<usize>> {
    let rest = &code[from..];
    let start = from + (rest.len() - rest.trim_start().len());
    let quote = code[start..]
        .chars()
        .next()
        .filter(|c| *c == '"' || *c == '\'')?;
    let close = code[start + 1..].find(quote)?;
    Some(start..start + 1 + close + 1)
}

/// The span of the string of `package = "<crate>"` in an inline table of a
/// dependency, after byte `from` of `code`.
fn package_value(code: &str, from: usize) -> Option<Range<usize>> {
    let at = from + code[from..].find("package")?;
    let after = at + "package".len();
    let rest = code[after..].trim_start();
    let eq = code.len() - rest.len();
    rest.strip_prefix('=')?;
    string_value(code, eq + 1)
}
