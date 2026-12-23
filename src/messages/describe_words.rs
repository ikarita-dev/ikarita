//! The lines that `describe` prints on standard output (29b).

use ikarita_model::{NAME, writer_words};

use crate::shown::shown;

/// The start of the last line with `--dry-run`.
pub const NOTHING_WRITTEN: &str = "Nothing was written (--dry-run). ";

/// The line of a text for a part: written, or already there.
#[must_use]
pub fn wrote(label: &str, file: &str, changed: bool) -> String {
    let label = shown(label);
    if changed {
        format!("{NAME}: wrote the description of {label} in {file}. Commit it with your change.")
    } else {
        format!("{NAME}: the description of {label} is already this text.")
    }
}

/// The line of a change in a file that git ignores (29a, D593): there is
/// nothing to commit.
#[must_use]
pub fn only_here(line: &str) -> String {
    let start = line.split(" Commit ").next().unwrap_or(line);
    format!("{start} git ignores this file, so the text is only on this computer.")
}

/// The line of `--remove`.
#[must_use]
pub fn removed(label: &str, file: Option<&str>) -> String {
    let label = shown(label);
    match file {
        Some(file) => format!(
            "{NAME}: removed the description of {label} from {file}. Commit it with your change."
        ),
        None => format!("{NAME}: {label} has no entry in a description file."),
    }
}

/// `1 description`, `2 descriptions`.
fn count(n: usize) -> String {
    format!("{n} description{}", if n == 1 { "" } else { "s" })
}

/// The last line of `--stale`.
#[must_use]
pub fn stale(n: usize) -> String {
    match n {
        0 => format!("{NAME}: no code changed after its description."),
        n => format!(
            "{NAME}: the code of {} changed after the text. This is only information.",
            count(n)
        ),
    }
}

/// The last line of `--import`.
#[must_use]
pub fn imported(n: usize) -> String {
    match n {
        0 => format!("{NAME}: there is no doc comment to import."),
        n => format!(
            "{NAME}: imported {} from doc comments. The comments stay in the code. Commit docs/{NAME}/.",
            count(n)
        ),
    }
}

/// The last line of `--prune`.
#[must_use]
pub fn pruned(n: usize) -> String {
    match n {
        0 => format!("{NAME}: each entry describes a part of the map."),
        n => format!(
            "{NAME}: removed {} of no part. Commit docs/{NAME}/.",
            count(n)
        ),
    }
}

/// The line of one entry of a list: the part, its file, its writer and its
/// date.
#[must_use]
pub fn item((part, file): (&str, &str), (by, at): (Option<&str>, Option<&str>)) -> String {
    let date = at.and_then(|at| at.get(..10)).unwrap_or("no date");
    format!(
        "{part}  {}  {date}  {}\n",
        shown(file),
        shown(writer_words(by.unwrap_or("unknown")))
    )
}
