//! The words for a file that says which parts there are, and that the tool
//! could not read (10d, `manifest-unread`; D1012).

use ikarita_model::{NAME, Unread};

use super::Notice;

/// At most this many files have their own line.
const LINES: usize = 5;

/// A reason of another program can be a long text.
const REASON: usize = 160;

/// `a/Cargo.toml:3 (<reason>)`, with what is known.
#[must_use]
pub fn unread_place(file: &Unread) -> String {
    let mut text = file.path.clone();
    if let Some(line) = file.line {
        text.push_str(&format!(":{line}"));
    }
    if let Some(reason) = &file.reason {
        let short: String = reason.trim().chars().take(REASON).collect();
        text.push_str(&format!(" ({})", short.trim_end_matches('.')));
    }
    text
}

/// What the map lacks because of the file, by its name.
fn lost(path: &str) -> &'static str {
    match path.rsplit('/').next().unwrap_or(path) {
        "Cargo.toml" => "its crate is",
        "go.mod" => "its Go module is",
        "wrangler.toml" | "wrangler.json" | "wrangler.jsonc" => "its data stores and jobs are",
        "package.json" | "composer.json" | "pyproject.toml" | "Pipfile" | "Gemfile" => "its app is",
        "tsconfig.json" | "jsconfig.json" => "some of its imports are",
        "vercel.json" => "its jobs are",
        name if name.ends_with(".gemspec") => "its gem is",
        name if name.ends_with(".yml") => "its jobs are",
        _ => "its parts are",
    }
}

/// `manifest-unread`: one warning for each file that a person can repair,
/// then one for the others. A template of new projects is no fault.
#[must_use]
pub fn manifests_unread(unread: &[Unread]) -> Vec<Notice> {
    let notice = |message: String| Notice {
        code: "manifest-unread",
        message,
    };
    let files: Vec<&Unread> = unread.iter().filter(|file| !file.template).collect();
    let mut lines: Vec<Notice> = files
        .iter()
        .take(LINES)
        .map(|file| {
            let lost = lost(&file.path);
            let they = if lost.ends_with(" are") {
                "they come"
            } else {
                "it comes"
            };
            notice(format!(
                "cannot read {}, so {lost} not on the map. Repair the file, and {they} back.",
                unread_place(file)
            ))
        })
        .collect();
    match files.len().saturating_sub(LINES) {
        0 => {}
        1 => lines.push(notice(format!(
            "cannot read 1 more file. docs/{NAME}/README.md names it."
        ))),
        more => lines.push(notice(format!(
            "cannot read {more} more files. docs/{NAME}/README.md names them."
        ))),
    }
    lines
}

/// The warning `foreign-file` (09a, step 5).
#[must_use]
pub fn foreign_file(path: &str) -> Notice {
    Notice {
        code: "foreign-file",
        message: format!(
            "{path} was not made by {NAME}. Move it out of docs/{NAME}/: {NAME} owns this folder."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(unread: &[Unread]) -> Vec<String> {
        let notices = manifests_unread(unread);
        notices.into_iter().map(|notice| notice.message).collect()
    }

    #[test]
    fn a_file_has_its_line_its_reason_and_what_the_map_lacks() {
        assert_eq!(
            texts(&[
                Unread::because("a/Cargo.toml", Some(3), "unclosed table"),
                Unread::file("web/package.json"),
                Unread::because("w/wrangler.toml", None, "it is not UTF-8 text."),
            ]),
            [
                "cannot read a/Cargo.toml:3 (unclosed table), so its crate is not on the map. Repair the file, and it comes back.",
                "cannot read web/package.json, so its app is not on the map. Repair the file, and it comes back.",
                "cannot read w/wrangler.toml (it is not UTF-8 text), so its data stores and jobs are not on the map. Repair the file, and they come back.",
            ]
        );
    }

    #[test]
    fn many_files_have_one_last_line_and_a_template_has_none() {
        let mut unread: Vec<Unread> = (0..8)
            .map(|at| Unread::file(&format!("{at}/go.mod")))
            .collect();
        unread[0].template = true;
        let lines = texts(&unread);
        assert_eq!(lines.len(), 6);
        assert!(lines[0].starts_with("cannot read 1/go.mod,"));
        assert_eq!(
            lines[5],
            format!("cannot read 2 more files. docs/{NAME}/README.md names them.")
        );
    }
}
