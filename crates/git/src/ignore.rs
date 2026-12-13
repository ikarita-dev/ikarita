//! Which paths git ignores (`git check-ignore`), for the warning
//! `map-folder-ignored` (10d).

use std::path::Path;

use super::{Git, GitError, failed};

impl Git {
    /// The paths (from the root) that git ignores and does not track,
    /// in the order of the list: `git check-ignore -- <paths>`, which
    /// exits 0 when it prints a path and 1 when git ignores none. It
    /// prints one path on each line, in double quotes with C escapes when
    /// the path has a control character, `"` or `\` (`-z` needs
    /// `--stdin`). A long list goes in calls of at most 1000 paths, so
    /// that no call passes the limit of the arguments of the system.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails.
    pub fn ignored(&self, root: &Path, paths: &[String]) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git check-ignore";
        let mut found = Vec::new();
        for chunk in paths.chunks(1000) {
            let mut args = vec!["-c", "core.quotePath=false", "check-ignore", "--"];
            args.extend(chunk.iter().map(String::as_str));
            let finished = self.call(root, &args, COMMAND)?;
            match finished.code {
                Some(0 | 1) => found.extend(
                    finished
                        .stdout
                        .split(|byte| *byte == b'\n')
                        .filter(|line| !line.is_empty())
                        .map(|line| String::from_utf8_lossy(&unquoted(line)).into_owned()),
                ),
                _ => return Err(failed(COMMAND, &finished.stderr)),
            }
        }
        Ok(found)
    }
}

/// A path as git prints it: in double quotes with C escapes (`\n`, `\t`,
/// `\"`, `\\`, `\ooo` for a byte), or as it is.
pub(crate) fn unquoted(line: &[u8]) -> Vec<u8> {
    let Some(inner) = line
        .strip_prefix(b"\"")
        .and_then(|rest| rest.strip_suffix(b"\""))
    else {
        return line.to_vec();
    };
    let mut out = Vec::with_capacity(inner.len());
    let mut bytes = inner.iter().copied();
    while let Some(byte) = bytes.next() {
        if byte != b'\\' {
            out.push(byte);
            continue;
        }
        let Some(code) = bytes.next() else { break };
        out.push(match code {
            b'a' => 7,
            b'b' => 8,
            b't' => b'\t',
            b'n' => b'\n',
            b'v' => 11,
            b'f' => 12,
            b'r' => b'\r',
            b'0'..=b'7' => {
                let digits = [
                    code,
                    bytes.next().unwrap_or(b'0'),
                    bytes.next().unwrap_or(b'0'),
                ];
                digits.iter().fold(0u8, |value, digit| {
                    value.wrapping_mul(8).wrapping_add(digit.wrapping_sub(b'0'))
                })
            }
            other => other,
        });
    }
    out
}
