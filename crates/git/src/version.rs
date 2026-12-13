//! The version of git (10a): the first three numbers after
//! `git version `, and the oldest version that the tool needs.

use std::fmt;

/// A version of git: three numbers, compared number by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

/// Git 2.31, the first version with `--path-format=absolute` (10a, 13a).
pub const OLDEST: GitVersion = GitVersion {
    major: 2,
    minor: 31,
    patch: 0,
};

impl GitVersion {
    /// The version in the output of `git --version`, for example
    /// `git version 2.39.5 (Apple Git-154)`: the three numbers after
    /// `git version `, joined by `.`. `None` when the text has no such
    /// numbers.
    #[must_use]
    pub fn parse(text: &str) -> Option<GitVersion> {
        let rest = text.strip_prefix("git version ")?;
        let mut numbers = rest.splitn(4, '.');
        let mut next = |last: bool| -> Option<u64> {
            let piece = numbers.next()?;
            let digits: &str = if last {
                let end = piece
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(piece.len());
                &piece[..end]
            } else {
                piece
            };
            if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            digits.parse().ok()
        };
        Some(GitVersion {
            major: next(false)?,
            minor: next(false)?,
            patch: next(true)?,
        })
    }
}

impl fmt::Display for GitVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}
