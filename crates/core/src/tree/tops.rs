//! The folders at the top of an App or of the repository, as the rows of the
//! list "Parts" have them (33a, D759): the picture shows a box for each one,
//! with the name and the reason of its row.

use super::words::MAP;
use super::{PartTree, Row};

/// One folder at the top, with its row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TopFolder {
    /// The path of the row from the root: a chain of single folders is one
    /// row.
    pub path: String,
    /// The name of the row, with a final `/`.
    pub name: String,
    /// Why no part is in it; for a folder with a part or with no reason, the
    /// number of its parts or of its files (D773).
    pub text: String,
    /// True when `text` is such a number, or other words than the row has.
    pub is_counted: bool,
    /// The part that the row carries, by its position in the map.
    pub part: Option<usize>,
}

/// What is directly in one folder of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Top {
    pub folders: Vec<TopFolder>,
    /// The names of its files.
    pub files: Vec<String>,
}

/// The text of a row: the position of its reason, its sign and its name.
struct Text<'a> {
    word: Option<usize>,
    removed: bool,
    name: &'a str,
}

fn read(text: &str) -> Text<'_> {
    let name = text.strip_suffix('/').unwrap_or(text);
    let (before, name) = name.rsplit_once('/').unwrap_or(("", name));
    Text {
        word: before
            .trim_end_matches(|sign: char| !sign.is_ascii_digit())
            .parse()
            .ok(),
        removed: before.ends_with('-'),
        name,
    }
}

/// The text and the items of the row of a folder that is not removed.
fn folder(row: &Row) -> Option<(Text<'_>, &[Row])> {
    let Row::Folder(rows) = row else {
        return None;
    };
    let (Some(Row::File(text)), items) = (rows.first(), rows.get(1..)?) else {
        return None;
    };
    let text = read(text);
    (!text.removed).then_some((text, items))
}

/// `12 parts inside`, or `3 files`: what is below the row.
fn inside(items: &[Row]) -> String {
    let own = usize::from(matches!(items.first(), Some(Row::Part(_))));
    let (mut parts, mut files) = (0, 0);
    let mut open = vec![&items[own..]];
    while let Some(rows) = open.pop() {
        for row in rows {
            match row {
                Row::Part(at) => parts += usize::from(*at >= 0),
                Row::File(_) => files += usize::from(is_file(row)),
                Row::Folder(_) => open.extend(folder(row).map(|(_, items)| items)),
            }
        }
    }
    match (parts, files) {
        (0, 1) => "1 file".to_owned(),
        (0, _) => format!("{files} files"),
        (1, _) => "1 part inside".to_owned(),
        _ => format!("{parts} parts inside"),
    }
}

fn is_file(row: &Row) -> bool {
    file_name(row).is_some()
}

/// The name of a file that is not removed.
fn file_name(row: &Row) -> Option<String> {
    let Row::File(text) = row else {
        return None;
    };
    let text = read(text);
    (!text.removed).then(|| text.name.to_owned())
}

/// The only item of a folder, when it is a folder with no other part in the
/// row.
fn only(items: &[Row]) -> Option<(Text<'_>, &[Row])> {
    let parts = items.iter().take_while(|row| matches!(row, Row::Part(_)));
    if parts.count() > 1 || items.iter().any(is_file) {
        return None;
    }
    let mut folders = items.iter().filter_map(folder);
    let first = folders.next()?;
    folders.next().is_none().then_some(first)
}

impl PartTree {
    /// The folders and the number of files directly in the folder `path`;
    /// `.` is the root folder.
    #[must_use]
    pub fn top(&self, path: &str) -> Top {
        let mut rows: &[Row] = &self.rows;
        let mut above = String::new();
        for step in path.split('/').filter(|step| *step != ".") {
            let found = rows.iter().filter_map(folder);
            let Some((_, items)) = found.into_iter().find(|(text, _)| text.name == step) else {
                return Top::default();
            };
            rows = items;
            above = format!("{above}{step}/");
        }
        Top {
            folders: rows
                .iter()
                .filter_map(folder)
                .map(|(text, items)| self.folder(&above, &text, items))
                // The committed map is no part of the app.
                .filter(|folder| folder.text != MAP)
                .collect(),
            files: rows.iter().filter_map(file_name).collect(),
        }
    }

    fn folder(&self, above: &str, text: &Text<'_>, mut items: &[Row]) -> TopFolder {
        let word = |text: &Text<'_>| text.word.and_then(|at| self.words.get(at)).cloned();
        let mut name = format!("{}/", text.name);
        let mut last = word(text);
        while let Some((inner, below)) = only(items) {
            let next = word(&inner);
            // A folder with files that are not listed is its own row.
            if next
                .as_ref()
                .is_some_and(|word| word.ends_with(" not listed"))
            {
                break;
            }
            name = format!("{name}{}/", inner.name);
            (last, items) = (next, below);
        }
        let last = last.filter(|word| !word.is_empty());
        TopFolder {
            path: format!("{above}{}", name.trim_end_matches('/')),
            name,
            is_counted: last.is_none(),
            part: match items.first() {
                Some(Row::Part(at)) => usize::try_from(*at).ok(),
                _ => None,
            },
            text: last.unwrap_or_else(|| inside(items)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PartTree, Row};

    fn file(text: &str) -> Row {
        Row::File(text.to_owned())
    }

    fn folder(text: &str, items: &[Row]) -> Row {
        Row::Folder([&[file(text)], items].concat())
    }

    #[test]
    fn a_top_folder_has_the_name_and_the_reason_of_its_row() {
        let tree = PartTree {
            words: vec!["test code".to_owned(), "empty".to_owned()],
            rows: vec![
                Row::Part(0),
                folder(
                    "0/.github/",
                    &[folder("0+/workflows/", &[file("0+/ci.yml")])],
                ),
                folder("1/bin/", &[]),
                folder("0-/old/", &[file("0-/a.txt")]),
                folder(
                    "src/",
                    &[Row::Part(1), folder("api/", &[file("a.rs"), file("b.rs")])],
                ),
                file("README.md"),
                file("-/gone.md"),
            ],
            in_files: Vec::new(),
        };
        let top = tree.top(".");
        let all: Vec<_> = top
            .folders
            .iter()
            .map(|f| (f.path.as_str(), f.text.as_str()))
            .collect();
        assert_eq!(
            all,
            [
                (".github/workflows", "test code"),
                ("bin", "empty"),
                ("src/api", "2 files")
            ]
        );
        assert_eq!(top.files, ["README.md"]);
        assert_eq!(tree.top("src").folders[0].path, "src/api");
        assert_eq!(tree.top("src/api").files, ["a.rs", "b.rs"]);
        assert_eq!(tree.top("no/such"), super::Top::default());
    }
}
