//! The text of the block and its place in a file (D340). Pure functions.
//!
//! The block starts with the line `<!-- <NAME>:start <version> -->` and
//! ends with the line `<!-- <NAME>:end -->`. Its version is the version
//! of the tool that wrote it: a tool never writes over a block of a newer
//! version.

use std::cmp::Ordering;

use ikarita_model::NAME;

use crate::settings::Template;
use crate::version::Version;

/// The start of the first marker line, before the version.
fn start_text() -> String {
    format!("<!-- {NAME}:start")
}

/// The second marker line.
fn end_line() -> String {
    format!("<!-- {NAME}:end -->")
}

/// The block of the version, with a LF at the end of each line. Its
/// rule of the descriptions follows the state of `<name>.toml` (D355):
/// before a template, agents add no description comments and name
/// `<name> template` to the person; after it, they write the description
/// of each file that they change, in the template, or with `<name>
/// describe` when the descriptions are in the description file (D520).
#[must_use]
pub fn block(version: &str, template: Option<Template>) -> String {
    let rule = match template {
        Some(Template::File) => format!(
            "2. When a part that you change has no description, or its description
   no longer says what it does, run
   `{NAME} describe <path> \"<what it does>\" --by <your tool/model>`
   in the same change. The first sentence says what the part does for the
   app. Never add description comments to code files.
3. Never edit `docs/{NAME}/` by hand.

Each commit prints the changed parts with no description, and
`{NAME} check` in CI fails on them. {NAME} writes this block and keeps it
current: do not edit it.
"
        ),
        Some(_) => format!(
            "2. When a file that you change has no description (\"No description
   in the code.\"), write its description at the top of the file, in the
   template of `{NAME}.toml`, in the same change. In a .vue, .svelte or
   .astro file, write it at the top of the first script block (Astro: the
   --- block). In a Ruby file, write it as # lines directly above the
   class or module of the file. The first sentence says what the part
   does for the app.
   The skill `{NAME}` gives the rule of each language.
3. Never edit `docs/{NAME}/` by hand.

Each commit prints the changed parts with no description, and
`{NAME} check` in CI fails on them. {NAME} writes this block and keeps it
current: do not edit it.
"
        ),
        None => format!(
            "2. Do not add description comments that nobody asked for: this
   repository has no description template yet. When the person asks
   about the missing descriptions, tell them to run `{NAME} template`.
   Never choose the template yourself.
3. Never edit `docs/{NAME}/` by hand.

{NAME} writes this block and keeps it current: do not edit it.
"
        ),
    };
    format!(
        "{start} {version} -->
## The map of this repository ({NAME})

`docs/{NAME}/` is the map of the architecture of this repository. The tool
{NAME} writes it from the code at each commit.

Before you change code:

1. Read `docs/{NAME}/README.md`. Then read the page of each part that you
   will change, and its \"Used by\": these parts can break.
{rule}{end}
",
        start = start_text(),
        end = end_line(),
    )
}

/// The result of the merge of the block into the text of a file.
#[derive(Debug, PartialEq, Eq)]
pub enum Merged {
    /// The file already has this block, or a block of a newer version.
    Same,
    /// The new text of the file.
    Changed(String),
    /// The markers are not one start line before one end line.
    Broken,
}

/// The line without its line end (`\n` or `\r\n`).
fn bare(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

/// True when the line is a start line.
fn is_start(line: &str) -> bool {
    bare(line).starts_with(&format!("{} ", start_text())) && bare(line).ends_with(" -->")
}

/// True when the line is the end line.
fn is_end(line: &str) -> bool {
    bare(line) == end_line()
}

/// True when the text has a marker line.
#[must_use]
pub fn has_markers(text: &str) -> bool {
    text.split_inclusive('\n')
        .any(|line| is_start(line) || is_end(line))
}

/// True when the text imports `AGENTS.md` with the `@` form of Claude
/// Code: a word `@AGENTS.md` or `@./AGENTS.md`.
#[must_use]
pub fn imports_agents(text: &str) -> bool {
    text.split_whitespace()
        .any(|word| matches!(word, "@AGENTS.md" | "@./AGENTS.md"))
}

/// The version of a start line, when it is one.
fn version_of(line: &str) -> Option<Version> {
    let rest = bare(line).strip_prefix(&start_text())?;
    Version::parse(rest.trim().strip_suffix("-->")?.trim())
}

/// The text with the block of the version: a file with no markers gets
/// the block at its end, after one empty line; a file with one pair gets
/// the block in place of the lines from the start line to the end line.
/// No file (`None`) gives the block alone. The block takes the line ends
/// of the file (`\r\n` when the file has one).
#[must_use]
pub fn merged(text: Option<&str>, version: &str, template: Option<Template>) -> Merged {
    let mut new = block(version, template);
    let Some(text) = text else {
        return Merged::Changed(new);
    };
    if text.contains("\r\n") {
        new = new.replace('\n', "\r\n");
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let starts: Vec<usize> = (0..lines.len()).filter(|i| is_start(lines[*i])).collect();
    let ends: Vec<usize> = (0..lines.len()).filter(|i| is_end(lines[*i])).collect();
    match (starts.as_slice(), ends.as_slice()) {
        ([], []) => {
            let mut out = text.to_owned();
            let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
            if !out.is_empty() {
                if !out.ends_with('\n') {
                    out.push_str(eol);
                }
                out.push_str(eol);
            }
            out.push_str(&new);
            Merged::Changed(out)
        }
        ([start], [end]) if start < end => {
            let newer = match (version_of(lines[*start]), Version::parse(version)) {
                (Some(found), Some(tool)) => found.cmp(&tool) == Ordering::Greater,
                _ => false,
            };
            let old: String = lines[*start..=*end].concat();
            let mut replacement = new;
            if !old.ends_with('\n') {
                // The end line was the last line of the file, with no
                // line end: keep it so.
                replacement.truncate(replacement.trim_end_matches(['\n', '\r']).len());
            }
            if newer || old == replacement {
                return Merged::Same;
            }
            let out = format!(
                "{}{replacement}{}",
                lines[..*start].concat(),
                lines[*end + 1..].concat()
            );
            Merged::Changed(out)
        }
        _ => Merged::Broken,
    }
}
