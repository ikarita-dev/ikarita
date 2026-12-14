//! The hook script (11b, "The hook scripts"): one text for each event,
//! with the absolute path of the binary that wrote it.

use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use ikarita_model::NAME;

use crate::messages::hook_no_tool;

/// The start of the second line of a hook script of the tool: a file is
/// the script of the tool when its second line starts with it (11b).
#[must_use]
pub fn mark() -> String {
    format!("# Written by {NAME}")
}

/// The path in single quotes for `sh`, with each `'` written as `'\''`.
fn quoted(bytes: &[u8]) -> Vec<u8> {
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

/// The bytes of the hook script of the event, for the binary at the path.
#[must_use]
pub fn script(event: &str, program: &Path) -> Vec<u8> {
    let running = format!("{}_HOOK_RUNNING", NAME.to_ascii_uppercase());
    let path = quoted(program.as_os_str().as_bytes());
    let no_tool = quoted(format!("{NAME}: {}", hook_no_tool()).as_bytes());
    let mut text = Vec::new();
    text.extend_from_slice(
        format!(
            "#!/bin/sh\n{} (hook script 1). Do not edit: {NAME} writes this file again.\n\
             [ -n \"${running}\" ] && exit 0\n\
             {running}=1\n\
             export {running}\n\
             kept=\"$(dirname \"$0\")/{event}.before-{NAME}\"\n\
             if [ -f \"$kept\" ] && [ -x \"$kept\" ]; then\n  \"$kept\" \"$@\" || exit $?\nfi\n\
             if command -v {NAME} >/dev/null 2>&1; then\n  {NAME} hook {event} \"$@\" </dev/null || true\n\
             elif [ -x ",
            mark()
        )
        .as_bytes(),
    );
    text.extend_from_slice(&path);
    text.extend_from_slice(b" ]; then\n  ");
    text.extend_from_slice(&path);
    text.extend_from_slice(
        format!(" hook {event} \"$@\" </dev/null || true\nelse\n  echo ").as_bytes(),
    );
    text.extend_from_slice(&no_tool);
    text.extend_from_slice(b" >&2\nfi\nexit 0\n");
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
