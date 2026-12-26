//! The lists of the comment (D1045): the first rows are open, and the others are in a closed list with a limit.

use super::Form;

/// The most open rows of the parts and of the URLs.
pub const ROWS: usize = 6;
/// The most open lines of each kind of difference.
pub const LINES: usize = 4;
/// The most names in a closed list.
const NAMES: usize = 200;

/// The open rows and the closed ones. One row over the limit is open too: a
/// closed list of one row helps no person.
pub fn split<T>(all: &[T], most: usize) -> (&[T], &[T]) {
    if all.len() <= most + 1 {
        (all, &[])
    } else {
        all.split_at(most)
    }
}

/// `1 part`, `2 parts`.
pub fn count(number: usize, one: &str, many: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { many })
}

/// A closed list: the words that show, then the rows. `made` gives the lines
/// for these rows, and a last line counts the ones over the limit.
pub fn closed<T>(
    words: &str,
    all: &[T],
    form: Form,
    made: impl FnOnce(&[T]) -> Vec<String>,
) -> Vec<String> {
    if all.is_empty() {
        return Vec::new();
    }
    if form.short {
        return vec![String::new(), format!("{words}.")];
    }
    let shown = &all[..all.len().min(NAMES)];
    let mut lines = vec![
        String::new(),
        format!("<details><summary>{words}</summary>"),
        String::new(),
    ];
    lines.extend(made(shown));
    if all.len() > shown.len() {
        lines.extend([String::new(), format!("+{} more", all.len() - shown.len())]);
    }
    lines.extend([String::new(), "</details>".to_owned()]);
    lines
}
