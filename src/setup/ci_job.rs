//! The CI job file (11c, "The CI job file"): its exact text for a
//! repository with and without a Go module, the choice of the `go.mod`,
//! its writing at the first map, and the change of its line
//! `<NAME>_VERSION` when the map gets a newer version.

use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::Path;

use ikarita_model::{Map, NAME};
use ikarita_reader_go::GO_MODULE;

use super::safe_write::{writable_place, write_file};

use super::comment_job;
use crate::guarded::{has_bytes, read_inside};

pub(super) mod older;

/// The path of the CI job file, from the root.
#[must_use]
pub fn job_path() -> String {
    format!(".github/workflows/{NAME}.yml")
}

/// The two CI job files of the tool: the check, and the comment of a pull
/// request (37b). A raise of the version changes both.
#[must_use]
pub fn job_paths() -> [String; 2] {
    [job_path(), comment_job::comment_job_path()]
}

/// The first line of the file: the tool changes a file only when its
/// first line is this line, or the first line of an older text
/// (`older`).
fn first_line() -> String {
    format!(
        "# Written by {NAME}. When you did not change this file, {NAME} writes it again at a new version; else it changes only the line {}_VERSION. It checks that docs/{NAME}/ is the map of the code, and it names each changed part with no description.",
        NAME.to_ascii_uppercase()
    )
}

/// The start of the line of the version, up to its value.
pub(super) fn version_key() -> String {
    format!("      {}_VERSION: \"", NAME.to_ascii_uppercase())
}

/// The step `setup-go` for the `go.mod` (from the root), if any: the path
/// is a YAML string in double quotes.
pub(super) fn go_step(go_mod: Option<&str>) -> String {
    go_mod.map_or_else(String::new, |path| {
        let escaped = path.replace('\\', "\\\\").replace('"', "\\\"");
        format!(
            "      - uses: actions/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7.1.0\n        with:\n          go-version-file: \"{escaped}\"\n          cache: false\n"
        )
    })
}

/// The text of the file for the version of the tool and the `go.mod`
/// (from the root) of the step `setup-go`, if any. The check gets the
/// base commit of the change (D343): the first parent of the merge commit
/// of a pull request, and the commit before a push; so the checkout has
/// two commits for a pull request and the whole history for a push.
#[must_use]
pub fn job_text(version: &str, go_mod: Option<&str>) -> String {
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
          fetch-depth: ${{{{ github.event_name == 'pull_request' && 2 || 0 }}}}
      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        id: cache
        with:
          path: ~/.cargo/bin/{NAME}
          key: {NAME}-${{{{ env.{upper}_VERSION }}}}-${{{{ runner.os }}}}-${{{{ runner.arch }}}}
      - name: Install {NAME}
        if: steps.cache.outputs.cache-hit != 'true'
        run: cargo install {NAME} --locked --version \"${upper}_VERSION\"
{go}      - name: Check the map and the descriptions
        env:
          {upper}_BASE: ${{{{ github.event_name == 'pull_request' && 'HEAD^1' || github.event.before }}}}
          {upper}_DESCRIPTIONS: ${{{{ vars.{upper}_DESCRIPTIONS }}}}
        run: {NAME} check
",
        first = first_line(),
        key = version_key(),
        go = go_step(go_mod),
    )
}

/// The `go.mod` of the CI job (11c): of the Go modules of the map, the one
/// whose `go` line has the highest version, the first in byte order of
/// the path for equal versions. A file that cannot be read counts as one
/// with no `go` line.
#[must_use]
pub fn go_mod_of(root: &Path, map: &Map) -> Option<String> {
    let mut modules: Vec<(String, String)> = map
        .parts
        .iter()
        .filter(|part| part.kind.as_str() == GO_MODULE.value)
        .map(|part| {
            let text = read_inside(root, &part.code.path).unwrap_or_default();
            (
                part.code.path.clone(),
                go_line(&String::from_utf8_lossy(&text)),
            )
        })
        .collect();
    modules.sort_by(|(a_path, a), (b_path, b)| compare_go(b, a).then_with(|| a_path.cmp(b_path)));
    modules.into_iter().next().map(|(path, _)| path)
}

/// The version of the `go` line of a `go.mod`; `1.16` when it has none
/// (11c).
#[must_use]
pub fn go_line(text: &str) -> String {
    text.lines()
        .filter_map(|line| {
            let line = line.split("//").next().unwrap_or_default().trim();
            let rest = line.strip_prefix("go")?;
            rest.starts_with([' ', '\t'])
                .then(|| rest.trim().to_owned())
                .filter(|version| !version.is_empty())
        })
        .next()
        .unwrap_or_else(|| "1.16".to_owned())
}

/// Compares two versions of Go (11c): by the numbers of `x.y.z`, a missing
/// number is 0; a pre-release is lower than the release of its numbers;
/// two pre-releases of the same numbers compare by the bytes of their
/// text.
#[must_use]
pub fn compare_go(a: &str, b: &str) -> Ordering {
    let split = |text: &str| -> ([u64; 3], bool) {
        let end = text
            .find(|letter: char| !letter.is_ascii_digit() && letter != '.')
            .unwrap_or(text.len());
        let mut numbers = [0u64; 3];
        for (slot, piece) in numbers.iter_mut().zip(text[..end].split('.')) {
            *slot = piece.parse().unwrap_or(0);
        }
        (numbers, end < text.len())
    };
    let ((a_numbers, a_pre), (b_numbers, b_pre)) = (split(a), split(b));
    a_numbers.cmp(&b_numbers).then(match (a_pre, b_pre) {
        (false, false) => Ordering::Equal,
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (true, true) => a.as_bytes().cmp(b.as_bytes()),
    })
}

/// What the setup did with the CI job file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobFile {
    /// The file was written (or would be, with `--dry-run`).
    Written,
    /// A different file has the path.
    NotWritten,
    /// The file has the bytes already: nothing to do.
    Same,
}

/// Writes one of the two CI job files, only when no file has its path. With `dry_run`, nothing is written.
///
/// # Errors
///
/// The error of the write; a folder on the way that is a symbolic link
/// or a file is an error too.
pub fn write_job(root: &Path, path: &str, text: &str, dry_run: bool) -> io::Result<JobFile> {
    match fs::symlink_metadata(root.join(path)) {
        Ok(_) if has_bytes(root, path, text.as_bytes()) => {
            return Ok(JobFile::Same);
        }
        Ok(_) => return Ok(JobFile::NotWritten),
        Err(_) => {}
    }
    if !dry_run {
        writable_place(root, path)?;
        write_file(root, path, text.as_bytes(), 0o644)?;
    }
    Ok(JobFile::Written)
}

/// Changes the value of the line of the version of a CI job file to the
/// version of the tool (11c), only when the file is a regular file whose
/// first line is the first line of the tool. True when the file changed.
///
/// # Errors
///
/// The error of the write.
pub fn raise_version(root: &Path, path: &str, version: &str) -> io::Result<bool> {
    let full = root.join(path);
    if !fs::symlink_metadata(&full).is_ok_and(|meta| meta.is_file())
        || writable_place(root, path).is_err()
    {
        return Ok(false);
    }
    let text = String::from_utf8_lossy(&read_inside(root, path)?).into_owned();
    let Some(changed) = raised_text(&text, version) else {
        return Ok(false);
    };
    write_file(root, path, changed.as_bytes(), 0o644)?;
    Ok(true)
}

/// The text of a CI job file at a raise of the version (11c): the text
/// of this version when the file is an older text of the tool that the
/// person did not change (D343, `older`); else the same file with the
/// value of the line of the version changed to the version. None when
/// the first line is not a first line of the tool, or when nothing
/// changes.
#[must_use]
pub fn raised_text(text: &str, version: &str) -> Option<String> {
    let first = text.split('\n').next().unwrap_or_default();
    if first == older::first_line()
        || first == older::alpha_9_first_line()
        || first == older::alpha_10_first_line()
    {
        if let Some(new) = older::upgraded(text, version) {
            return Some(new);
        }
    } else if first != first_line() && first != comment_job::first_line() {
        return None;
    }
    let key = version_key();
    let changed: Vec<String> = text
        .split('\n')
        .map(|line| match line.strip_prefix(&key) {
            Some(_) => format!("{key}{version}\""),
            None => line.to_owned(),
        })
        .collect();
    let changed = changed.join("\n");
    (changed != text).then_some(changed)
}
