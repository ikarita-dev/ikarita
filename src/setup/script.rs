//! The hook script (11b, "The hook scripts"): one text for each event,
//! with the absolute path of the binary that wrote it.

use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use ikarita_model::NAME;

use super::search_path::ONLY_ABSOLUTE;
use crate::commands::readme_path;
use crate::messages::hook_no_tool;

/// The start of the second line of a hook script of the tool: a file is
/// the script of the tool when its second line starts with it (11b).
#[must_use]
pub fn mark() -> String {
    format!("# Written by {NAME}")
}

/// The path in single quotes for `sh`, with each `'` written as `'\''`.
pub(super) fn quoted(bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![b'\''];
    for byte in bytes {
        if *byte == b'\'' {
            out.extend_from_slice(b"'\\''");
        } else {
            out.push(*byte);
        }
    }
    out.push(b'\'');
    out
}

/// The bytes of a text that `quoted` wrote at the start of `rest`, and
/// the bytes after it; `None` when `rest` does not start with one.
pub(super) fn unquoted(mut rest: &[u8]) -> Option<(Vec<u8>, &[u8])> {
    let mut out = Vec::new();
    loop {
        rest = rest.strip_prefix(b"'")?;
        let end = rest.iter().position(|byte| *byte == b'\'')?;
        out.extend_from_slice(&rest[..end]);
        rest = &rest[end + 1..];
        match rest.strip_prefix(b"\\'") {
            Some(after) => {
                out.push(b'\'');
                rest = after;
            }
            None => return Some((out, rest)),
        }
    }
}

/// True for the events whose kept hook runs after the tool (11b): git
/// ignores their exit code, and the tool replaces the commit there, so the
/// kept hook sees the commit that stays on the branch.
fn tool_first(event: &str) -> bool {
    matches!(event, "post-commit" | "post-merge")
}

/// The silent probe of the tool on the `PATH` (11b): `help hook` exits 0
/// in a tool that has `hook`, and gives a usage error (exit 2) in an older
/// tool with no `hook` (0.1.0-alpha.1). It needs no repository and writes
/// nothing.
fn probe() -> String {
    format!("command -v {NAME} >/dev/null 2>&1 && {NAME} help hook >/dev/null 2>&1")
}

/// The lines that run the tool for the event: never a failure (D73).
/// The tool of the `PATH` runs the hook only when the probe passes; else
/// the binary at the path runs it, so an older tool prints nothing. Only
/// the events before a commit print a line when no tool can run the hook:
/// the usage error of the older tool, else the line of a missing tool, so
/// a commit prints it one time (audit of M2, finding 19).
fn tool_part(event: &str, program: &Path) -> Vec<u8> {
    let path = quoted(program.as_os_str().as_bytes());
    let run = format!(" hook {event} \"$@\" </dev/null || true\n");
    // In a subshell: the kept hook has the `PATH` of the person.
    let mut text = format!(
        "(\n{ONLY_ABSOLUTE}\nif {}; then\n  {NAME}{run}elif [ -x ",
        probe()
    )
    .into_bytes();
    text.extend_from_slice(&path);
    text.extend_from_slice(b" ]; then\n  ");
    text.extend_from_slice(&path);
    text.extend_from_slice(run.as_bytes());
    if !tool_first(event) {
        let no_tool = quoted(format!("{NAME}: {}", hook_no_tool()).as_bytes());
        text.extend_from_slice(
            format!("elif command -v {NAME} >/dev/null 2>&1; then\n  {NAME}{run}else\n  echo ")
                .as_bytes(),
        );
        text.extend_from_slice(&no_tool);
        text.extend_from_slice(b" >&2\n");
    }
    text.extend_from_slice(b"fi\n)\n");
    text
}

/// The bytes of the hook script of the event, for the binary at the path.
#[must_use]
pub fn script(event: &str, program: &Path) -> Vec<u8> {
    text(event, program, false)
}

/// The bytes of the hook script of the event for a shared folder of hooks
/// (11b, "The command hooks", D189): the part of the tool runs only in a
/// repository with the README of the map, so the script starts no
/// program in each other repository of the person.
#[must_use]
pub fn shared_script(event: &str, program: &Path) -> Vec<u8> {
    text(event, program, true)
}

/// The function that gives the script of an event for a binary: `script`
/// or `shared_script`.
pub type ScriptOf = fn(&str, &Path) -> Vec<u8>;

fn text(event: &str, program: &Path, shared: bool) -> Vec<u8> {
    let running = format!("{}_HOOK_RUNNING", NAME.to_ascii_uppercase());
    let kept =
        b"if [ -f \"$kept\" ] && [ -x \"$kept\" ]; then\n  \"$kept\" \"$@\" || exit $?\nfi\n";
    let readme = readme_path();
    let (version, note) = if shared {
        (
            "shared hook script 2",
            format!("# In a repository with no {readme}, only the kept hook runs.\n"),
        )
    } else {
        ("hook script 6", String::new())
    };
    let mut text = format!(
        "#!/bin/sh\n{} ({version}). Do not edit: {NAME} writes this file again.\n{note}\
         running=\"$(pwd -P):{event}\"\n\
         [ \"${running}\" = \"$running\" ] && exit 0\n\
         {running}=\"$running\"\n\
         export {running}\n\
         here=\"${{0%/*}}\"\n\
         [ \"$here\" = \"$0\" ] && here=.\n\
         kept=\"$here/before-{NAME}/{event}\"\n",
        mark()
    )
    .into_bytes();
    let mut tool = tool_part(event, program);
    if shared {
        let mut guarded = format!("if [ -f {readme} ]; then\n").into_bytes();
        guarded.append(&mut tool);
        guarded.extend_from_slice(b"fi\n");
        tool = guarded;
    }
    if tool_first(event) {
        text.extend_from_slice(&tool);
        text.extend_from_slice(kept);
    } else {
        text.extend_from_slice(kept);
        text.extend_from_slice(&tool);
    }
    text.extend_from_slice(b"exit 0\n");
    text
}

/// True when the bytes are a hook script of the tool: the second line
/// starts with the mark.
#[must_use]
pub fn is_script(bytes: &[u8]) -> bool {
    bytes
        .split(|byte| *byte == b'\n')
        .nth(1)
        .is_some_and(|line| line.starts_with(mark().as_bytes()))
}
