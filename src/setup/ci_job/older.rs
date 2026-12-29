//! The older texts of the CI job file (D343): the text that each version
//! of the tool from 0.1.0-alpha.2 to 0.1.0-alpha.8 wrote, and the text of
//! 0.1.0-alpha.9 to 0.1.0-alpha.18, which is the text of now with another
//! first line (D590). At a raise of the version, a file that is exactly one of these
//! texts, with any version and any `go.mod`, becomes the text of the
//! tool. A file that the person changed keeps its text; only its line of
//! the version changes.

use ikarita_model::NAME;

use super::{go_step, version_key};

/// The first line of the older text.
pub(super) fn first_line() -> String {
    format!(
        "# Written by {NAME}. {NAME} changes only the line {}_VERSION. It checks that docs/{NAME}/ is the map of the code.",
        NAME.to_ascii_uppercase()
    )
}

/// The first line of the text of 0.1.0-alpha.9.
pub(super) fn alpha_9_first_line() -> String {
    format!(
        "# Written by {NAME}. When you did not change this file, {NAME} writes it again at a new version; else it changes only the line {}_VERSION. It checks that docs/{NAME}/ is the map of the code and that each changed part has a description.",
        NAME.to_ascii_uppercase()
    )
}

/// The first line of the text of 0.1.0-alpha.10 to 0.1.0-alpha.18.
pub(super) fn alpha_10_first_line() -> String {
    format!(
        "# Written by {NAME}. When you did not change this file, {NAME} writes it again at a new version; else it changes only the line {}_VERSION. It checks that docs/{NAME}/ is the map of the code and, after a description template is chosen in {NAME}.toml, that each changed part has a description.",
        NAME.to_ascii_uppercase()
    )
}

/// The text of now for the version and the `go.mod`, with another first
/// line.
fn text_with(first: &str, version: &str, go_mod: Option<&str>) -> String {
    let now = super::job_text(version, go_mod);
    let rest = now.split_once('\n').map_or("", |(_, rest)| rest);
    format!("{first}\n{rest}")
}

/// The older text for the version and the `go.mod`.
fn older_text(version: &str, go_mod: Option<&str>) -> String {
    let upper = NAME.to_ascii_uppercase();
    format!(
        "{first}
name: {NAME}
on:
  push:
  pull_request:
permissions:
  contents: read
jobs:
  check:
    name: {NAME} check
    runs-on: ubuntu-latest
    timeout-minutes: 30
    env:
{key}{version}\"
      RUSTUP_TOOLCHAIN: stable
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        id: cache
        with:
          path: ~/.cargo/bin/{NAME}
          key: {NAME}-${{{{ env.{upper}_VERSION }}}}-${{{{ runner.os }}}}-${{{{ runner.arch }}}}
      - name: Install {NAME}
        if: steps.cache.outputs.cache-hit != 'true'
        run: cargo install {NAME} --locked --version \"${upper}_VERSION\"
{go}      - name: Check the map
        run: {NAME} check
",
        first = first_line(),
        key = version_key(),
        go = go_step(go_mod),
    )
}

/// The value of the YAML string in double quotes that starts the text,
/// with the escapes `\\` and `\"` of `go_step` undone.
fn unquoted(text: &str) -> Option<String> {
    let mut value = String::new();
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '"' => return Some(value),
            '\\' => value.push(letters.next()?),
            _ => value.push(letter),
        }
    }
    None
}

/// The version and the `go.mod` that a text of the tool has.
pub(in crate::setup) fn values(text: &str) -> Option<(&str, Option<String>)> {
    let key = version_key();
    let old_version = text
        .lines()
        .find_map(|line| line.strip_prefix(&key)?.strip_suffix('"'))?;
    let go_key = "          go-version-file: \"";
    let go_mod = match text.lines().find_map(|line| line.strip_prefix(go_key)) {
        Some(rest) => Some(unquoted(rest)?),
        None => None,
    };
    Some((old_version, go_mod))
}

/// The text of the tool for the version, when `text` is exactly the
/// older text for its own version and its own `go.mod`.
pub(super) fn upgraded(text: &str, version: &str) -> Option<String> {
    let (old_version, go_mod) = values(text)?;
    let go_mod = go_mod.as_deref();
    (older_text(old_version, go_mod) == text
        || [alpha_9_first_line(), alpha_10_first_line()]
            .iter()
            .any(|first| text_with(first, old_version, go_mod) == text))
    .then(|| super::job_text(version, go_mod))
}

#[cfg(test)]
mod tests {
    use super::{alpha_9_first_line, alpha_10_first_line, older_text, text_with, upgraded};
    use crate::setup::ci_job::{job_text, raised_text};

    #[test]
    fn an_older_file_that_nobody_changed_becomes_the_text_of_the_tool() {
        for go in [None, Some("go.mod"), Some("tools/my \"sync\"\\x/go.mod")] {
            let old = older_text("0.1.0-alpha.8", go);
            assert_eq!(upgraded(&old, "0.1.0"), Some(job_text("0.1.0", go)));
            assert_eq!(raised_text(&old, "0.1.0"), Some(job_text("0.1.0", go)));
        }
    }

    #[test]
    fn a_file_of_alpha_9_or_later_that_nobody_changed_becomes_the_text_of_the_tool() {
        for first in [alpha_9_first_line(), alpha_10_first_line()] {
            let text = |version: &str, go| text_with(&first, version, go);
            for go in [None, Some("go.mod")] {
                let old = text("0.1.0-alpha.9", go);
                assert_ne!(old, job_text("0.1.0-alpha.9", go));
                assert_eq!(raised_text(&old, "0.1.0"), Some(job_text("0.1.0", go)));
            }
            let changed = text("0.1.0-alpha.9", None).replace("ubuntu-latest", "ubuntu-24.04");
            assert_eq!(
                raised_text(&changed, "0.1.0"),
                Some(text("0.1.0", None).replace("ubuntu-latest", "ubuntu-24.04"))
            );
        }
    }

    #[test]
    fn a_changed_older_file_only_gets_the_version() {
        let old = older_text("0.1.0-alpha.8", None).replace("ubuntu-latest", "ubuntu-24.04");
        assert_eq!(upgraded(&old, "0.1.0"), None);
        let raised = raised_text(&old, "0.1.0").expect("raised");
        assert_eq!(
            raised,
            older_text("0.1.0", None).replace("ubuntu-latest", "ubuntu-24.04")
        );
    }

    #[test]
    fn the_text_of_the_tool_only_gets_the_version() {
        let now = job_text("0.1.0", None);
        assert_eq!(raised_text(&now, "0.2.0"), Some(job_text("0.2.0", None)));
        assert_eq!(raised_text(&now, "0.1.0"), None);
        assert_eq!(raised_text("name: other\n", "0.2.0"), None);
    }
}
