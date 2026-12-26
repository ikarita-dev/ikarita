//! What the page says about the files that a map could not read (12a, "The
//! note"; D1013). The words are made here, because the script of the page has a
//! limit. They have the path and the line. The reason can have words of the
//! file, so it stays in the terminal.

use ikarita_model::{NAME, Unread};
use serde::Serialize;

/// `a/Cargo.toml:3 and 2 more files`; `None` with no file. A template of new
/// projects is no fault of a person.
#[must_use]
pub fn unread_words<'a>(files: impl IntoIterator<Item = &'a Unread>) -> Option<String> {
    let mut files = files.into_iter().filter(|file| !file.template);
    let first = files.next()?;
    let mut words = first.path.clone();
    if let Some(line) = first.line {
        words.push_str(&format!(":{line}"));
    }
    match files.count() {
        0 => {}
        1 => words.push_str(" and 1 more file"),
        more => words.push_str(&format!(" and {more} more files")),
    }
    Some(words)
}

/// The lines of the note in each view.
#[derive(Serialize)]
pub struct UnreadData {
    structure: Vec<String>,
    change: Vec<String>,
    impact: Vec<String>,
}

impl UnreadData {
    /// `None` when each file was read. A file that both maps could not read
    /// changes nothing between them, so only the line of now names it.
    #[must_use]
    pub fn of(now: &[Unread], before: &[Unread], commit: Option<&str>) -> Option<Self> {
        let is_other = |file: &&Unread| now.iter().all(|own| own.path != file.path);
        let earlier = unread_words(before.iter().filter(is_other));
        let files = unread_words(now);
        if files.is_none() && earlier.is_none() {
            return None;
        }
        let line = |lost: &str| {
            let files = files.iter();
            files
                .map(|files| format!("{NAME} cannot read {files}, so {lost}."))
                .collect::<Vec<_>>()
        };
        let lost = "the map does not know what changed there";
        let mut change = line(lost);
        let short: String = commit.unwrap_or_default().chars().take(7).collect();
        let earlier = earlier.iter();
        change.extend(
            earlier.map(|files| format!("{NAME} could not read {files} at {short}, so {lost}.")),
        );
        Some(UnreadData {
            structure: line("its parts are not on the map"),
            change,
            impact: line("the map does not know what its parts use"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_its_line_the_others_a_number_and_a_template_no_word() {
        let mut template = Unread::file("new/Cargo.toml");
        template.template = true;
        assert_eq!(unread_words([&template]), None);
        let first = Unread::because("a/go.mod", Some(3), "a secret word");
        let second = Unread::file("b/go.mod");
        let words = |files: &[&Unread]| unread_words(files.iter().copied()).expect("words");
        assert_eq!(words(&[&template, &first]), "a/go.mod:3");
        assert_eq!(words(&[&first, &second]), "a/go.mod:3 and 1 more file");
        assert_eq!(
            words(&[&second, &first, &first]),
            "b/go.mod and 2 more files"
        );
    }

    #[test]
    fn a_file_of_both_maps_has_only_the_line_of_now() {
        let files = [Unread::file("a/go.mod")];
        let own = UnreadData::of(&files, &files, Some("0123456789")).expect("lines");
        assert_eq!((own.change.len(), own.structure.len()), (1, 1));
        let own = UnreadData::of(&[], &files, Some("0123456789")).expect("lines");
        assert!(own.structure.is_empty() && own.impact.is_empty());
        assert_eq!(
            own.change,
            [format!(
                "{NAME} could not read a/go.mod at 0123456, so the map does not know what changed there."
            )]
        );
        assert!(UnreadData::of(&[], &[], None).is_none());
    }
}
