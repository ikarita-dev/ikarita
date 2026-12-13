//! The parts of a `Cargo.toml` where the name can be (16a): the names of
//! crates (the key `name` of a target, the key or the `package` of a
//! dependency) and the values of `repository` and `homepage`.
//!
//! A `Cargo.toml` of the workspace writes each key on its own line, so the
//! task reads it line by line and remembers the table of each line.

use std::ops::Range;

#[derive(Default)]
pub struct Manifest {
    table: String,
}

impl Manifest {
    /// The byte spans of `line` where the name can be. Reads the lines in
    /// their order, to know the table of each line.
    pub fn allowed(&mut self, line: &str) -> Vec<Range<usize>> {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            return self.header(line);
        }
        let Some(eq) = top_level_equals(line) else {
            return Vec::new();
        };
        let key_text = &line[..eq];
        let key = unquote(key_text.trim());
        let key_start = key_text.len() - key_text.trim_start().len();
        let key_span = key_start..key_start + key_text.trim().len();
        let value_span = eq + 1..line.len();
        let table = self.table.as_str();
        let mut spans = Vec::new();
        if matches!(table, "package" | "lib" | "bin") && key == "name" {
            spans.push(value_span.clone());
        }
        if matches!(table, "package" | "workspace.package")
            && matches!(key, "repository" | "homepage")
        {
            spans.push(value_span.clone());
        }
        if is_dependency_table(table) {
            spans.push(key_span);
            spans.extend(package_value(line, value_span.start));
        }
        if dependency_name(table).is_some() && key == "package" {
            spans.push(value_span);
        }
        spans
    }

    /// A header `[table]` or `[[table]]`: remembers the table, and allows
    /// the name of a dependency in `[dependencies.<crate>]`.
    fn header(&mut self, line: &str) -> Vec<Range<usize>> {
        let inner = line
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim();
        self.table = inner.to_owned();
        match dependency_name(inner) {
            Some(name) => line
                .rfind(name)
                .map(|at| at..at + name.len())
                .into_iter()
                .collect(),
            None => Vec::new(),
        }
    }
}

fn is_dependency_table(table: &str) -> bool {
    ["dependencies", "dev-dependencies", "build-dependencies"]
        .iter()
        .any(|kind| table == *kind || table.ends_with(&format!(".{kind}")))
}

/// The name of the crate of a table `<dependencies>.<crate>`.
fn dependency_name(table: &str) -> Option<&str> {
    let (parent, name) = table.rsplit_once('.')?;
    is_dependency_table(parent).then(|| unquote(name))
}

fn unquote(text: &str) -> &str {
    text.trim_matches(|c| c == '"' || c == '\'')
}

/// The byte index of the first `=` of `line` that is not inside a string.
fn top_level_equals(line: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, '#') => return None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '=') => return Some(at),
            (Some(open), _) if c == open => quote = None,
            _ => {}
        }
    }
    None
}

/// The span of the string of `package = "<crate>"` in an inline table of a
/// dependency, from byte `from` of `line`.
fn package_value(line: &str, from: usize) -> Option<Range<usize>> {
    let at = from + line[from..].find("package")?;
    let rest = line[at + "package".len()..].trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    let body = rest.strip_prefix('"')?;
    let start = line.len() - body.len();
    let end = start + body.find('"')?;
    Some(start..end)
}
