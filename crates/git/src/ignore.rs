//! Which paths git ignores (`git check-ignore`), for the warning
//! `map-folder-ignored` (10d), and the rule that decides.

use std::path::Path;

use super::{Git, GitError, failed};

/// The rule that makes git ignore a path: the file of the rule as git names
/// it, its line there, and the pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgnoreRule {
    pub file: String,
    pub line: String,
    pub pattern: String,
}

impl Git {
    /// The rule that decides for the path (from the root), with
    /// `git check-ignore -v`, which prints
    /// `<file>:<line>:<pattern>\t<path>`; the file is in double quotes
    /// when its name needs it. `None` when no rule ignores the path. The
    /// index does not count: a tracked path can have a rule too.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn ignore_rule(&self, root: &Path, path: &str) -> Result<Option<IgnoreRule>, GitError> {
        const COMMAND: &str = "git check-ignore";
        let args = [
            "-c",
            "core.quotePath=false",
            "check-ignore",
            "-v",
            "--no-index",
            "--",
            path,
        ];
        let finished = self.call(root, &args, COMMAND)?;
        match finished.code {
            Some(0) => Ok(rule_of(&finished.stdout).filter(|rule| !rule.pattern.starts_with('!'))),
            Some(1) => Ok(None),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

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

/// The rule of one line of `git check-ignore -v`.
fn rule_of(out: &[u8]) -> Option<IgnoreRule> {
    let line = out.split(|byte| *byte == b'\n').next()?;
    let text = String::from_utf8_lossy(line);
    let (rule, _) = text.rsplit_once('\t')?;
    // The first `:<digits>:` ends the name of the file.
    let (at, line) = rule.match_indices(':').find_map(|(at, _)| {
        let (number, _) = rule[at + 1..].split_once(':')?;
        let is_number = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
        is_number.then_some((at, number))
    })?;
    Some(IgnoreRule {
        file: String::from_utf8_lossy(&unquoted(&rule.as_bytes()[..at])).into_owned(),
        line: line.to_owned(),
        pattern: rule[at + line.len() + 2..].to_owned(),
    })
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

#[cfg(test)]
mod tests;
