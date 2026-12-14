//! The mark of the tool in a `SKILL.md` (15, "The header"): the key
//! `<name>-version` inside `metadata`. A `SKILL.md` that has it, with the
//! `name` of the tool, was written by the tool. The file can be hostile,
//! so the read and the parse have limits.

use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use ikarita_model::NAME;
use yaml_rust2::YamlLoader;
use yaml_rust2::parser::{Event, Parser};

/// The most bytes that the tool reads of a `SKILL.md`. The text of the
/// skill is about 5 KB; a larger file is never the text, and has no mark.
pub const MAX_BYTES: usize = 64 * 1024;

/// The deepest nesting of the header that the tool parses.
const MAX_DEPTH: usize = 64;

/// What is at the path of a `SKILL.md`.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// A regular file: its first bytes, at most `MAX_BYTES + 1`.
    File(Vec<u8>),
    /// A symbolic link, a folder, a FIFO or another file that is not a
    /// regular file.
    NotFile,
}

/// Reads a `SKILL.md` with one open that never follows a symbolic link
/// and never waits (a FIFO), and at most `MAX_BYTES + 1` bytes. Each read
/// of a `SKILL.md` (`skill` and the note of `map`) uses it.
///
/// # Errors
///
/// The error of the system; `NotFound` when there is no file.
pub fn read_skill(path: &Path) -> io::Result<Found> {
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path);
    let file: File = match opened {
        Ok(file) => file,
        // A symbolic link at the path (`O_NOFOLLOW`).
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => return Ok(Found::NotFile),
        Err(error) => return Err(error),
    };
    if !file.metadata()?.is_file() {
        return Ok(Found::NotFile);
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    Ok(Found::File(bytes))
}

/// The version of the mark when the bytes are a file of the tool (15,
/// "The steps for each target", step 4): the first line is `---`, the
/// lines up to the next line `---` parse as YAML, and that YAML has
/// `name: <name>` and a string at `metadata.<name>-version`. Else `None`:
/// a foreign file. A file over `MAX_BYTES`, and a header with an anchor,
/// an alias or a nesting deeper than 64, have no mark.
#[must_use]
pub fn mark(bytes: &[u8]) -> Option<String> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.split('\n');
    if lines.next()? != "---" {
        return None;
    }
    let mut header = String::new();
    loop {
        let line = lines.next()?;
        if line == "---" {
            break;
        }
        header.push_str(line);
        header.push('\n');
    }
    if !plain(&header) {
        return None;
    }
    let documents = YamlLoader::load_from_str(&header).ok()?;
    let yaml = documents.first()?;
    if yaml["name"].as_str()? != NAME {
        return None;
    }
    let key = format!("{NAME}-version");
    yaml["metadata"][key.as_str()].as_str().map(str::to_owned)
}

/// True when the header parses with no anchor, no alias and a nesting of
/// at most `MAX_DEPTH`. The event parser stops at the first such event,
/// so a hostile header costs no memory and no stack.
fn plain(header: &str) -> bool {
    let mut parser = Parser::new_from_str(header);
    let mut depth = 0usize;
    loop {
        let Ok((event, _)) = parser.next_token() else {
            return false;
        };
        match event {
            Event::StreamEnd => return true,
            Event::Alias(_) => return false,
            Event::Scalar(_, _, anchor, _) if anchor != 0 => return false,
            Event::SequenceStart(anchor, _) | Event::MappingStart(anchor, _) => {
                depth += 1;
                if anchor != 0 || depth > MAX_DEPTH {
                    return false;
                }
            }
            Event::SequenceEnd | Event::MappingEnd => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
}
