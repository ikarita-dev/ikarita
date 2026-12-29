//! The compared point (13a, "The compared point"): the default rule,
//! `--since`, the words that the page shows, and the value `Compared` of a
//! snapshot (14a).

use std::path::Path;

use ikarita_git::{Git, GitError};
use serde::Serialize;

use super::kept::KeptFiles;
use super::looks::read_looks;
use super::time::{utc_date, utc_time};
use crate::errors::ErrorMessage;
use crate::messages::{of_git, short, since_not_commit};

/// The case of the compared point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Look,
    Parent,
    Since,
    FirstCommit,
    Shallow,
    NoCommit,
}

impl Case {
    /// The word of the case in a snapshot (14a).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Case::Look => "look",
            Case::Parent => "parent",
            Case::Since => "since",
            Case::FirstCommit => "first-commit",
            Case::Shallow => "shallow",
            Case::NoCommit => "no-commit",
        }
    }
}

/// The compared point of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparedPoint {
    /// The full commit of `HEAD`; none in a repository with no commit.
    pub head: Option<String>,
    pub case: Case,
    /// The full compared commit; none when there is nothing to compare.
    pub commit: Option<String>,
    /// The time of the case, in seconds since 1970: the time of the look,
    /// or the author time of the commit (parent, since). None when there
    /// is nothing to compare, or when git did not give the author time.
    pub time: Option<i64>,
    /// The author time of the compared commit: the time of the case
    /// "failed" (14a).
    pub author_time: Option<i64>,
    /// The text of `--since`, as the developer gave it.
    pub since: Option<String>,
}

/// The compared point in a snapshot (14a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Compared {
    pub case: &'static str,
    pub commit: Option<String>,
    pub time: Option<String>,
    pub since: Option<String>,
    pub message: Option<String>,
}

impl ComparedPoint {
    /// The words of the compared point (13a, "The words"), with the end
    /// about the changes that are not committed when `uncommitted` is
    /// true, in the cases look, parent and since.
    #[must_use]
    pub fn words(&self, uncommitted: bool) -> String {
        let commit = self.commit.as_deref().map_or("", short);
        let mut words = match self.case {
            Case::Look => format!(
                "Compared with {commit}, your last look on {}.",
                self.time.map(utc_date).unwrap_or_default()
            ),
            Case::Parent => format!(
                "Compared with {commit}, the parent of HEAD. No earlier look at an older commit of this branch."
            ),
            Case::Since => format!("Compared with {}.", self.since_words().unwrap_or_default()),
            Case::FirstCommit => return "Nothing to compare: HEAD is the first commit.".to_owned(),
            Case::Shallow => {
                return "Nothing to compare: the parent of HEAD is not in this clone (a shallow clone)."
                    .to_owned();
            }
            Case::NoCommit => {
                return "Nothing to compare: the repository has no commit yet.".to_owned();
            }
        };
        if uncommitted {
            words.push_str(" The map of now includes changes that are not committed.");
        }
        words
    }

    /// The words of the case "the map of the compared point failed", with
    /// the one-line message of the error.
    #[must_use]
    pub fn failed_words(&self, message: &str) -> String {
        let commit = self.commit.as_deref().map_or("", short);
        format!("No change to show: the map of {commit} could not be made. {message}")
    }

    /// The value `compared` of a snapshot; with `failure`, the case
    /// `failed` with the one-line message of the error.
    #[must_use]
    pub fn compared(&self, failure: Option<&str>) -> Compared {
        let (case, time) = match failure {
            Some(_) => ("failed", self.author_time),
            None => (self.case.word(), self.time),
        };
        Compared {
            case,
            commit: self.commit.clone(),
            time: time.map(utc_time),
            since: self.since_words().filter(|_| self.case == Case::Since),
            message: failure.map(str::to_owned),
        }
    }

    fn since_words(&self) -> Option<String> {
        Some(point_words(self.since.as_deref()?, self.commit.as_deref()?))
    }
}

/// `main (d92992e)`: the name that a person gave and its short commit. A
/// name that is this commit itself says nothing more, and no person reads a
/// full commit number (D1134).
#[must_use]
pub fn point_words(name: &str, commit: &str) -> String {
    let own = short(commit);
    if is_commit(name, commit) {
        return own.to_owned();
    }
    let is_full = |step: &str| {
        matches!(step.len(), 40 | 64) && step.bytes().all(|sign| sign.is_ascii_hexdigit())
    };
    let steps = name.split_inclusive(|sign: char| !sign.is_ascii_alphanumeric());
    let steps = steps.map(|step| {
        let word = step.trim_end_matches(|sign: char| !sign.is_ascii_alphanumeric());
        if is_full(word) {
            format!("{}{}", short(word), &step[word.len()..])
        } else {
            step.to_owned()
        }
    });
    format!("{} ({own})", steps.collect::<String>())
}

/// True when the text is the number of this commit, also a short one.
#[must_use]
pub fn is_commit(name: &str, commit: &str) -> bool {
    name.len() >= 4 && commit.starts_with(&name.to_ascii_lowercase())
}

/// A point with nothing to compare.
fn nothing(head: Option<String>, case: Case) -> ComparedPoint {
    ComparedPoint {
        head,
        case,
        commit: None,
        time: None,
        author_time: None,
        since: None,
    }
}

/// Chooses the compared point: `--since`, else the default rule (13a).
///
/// # Errors
///
/// `since-not-commit` when `--since` is not a commit; `git-missing` or
/// `git-failed` when a git call that the rule needs fails.
pub fn compared_point(
    git: &Git,
    top: &Path,
    kept: &KeptFiles,
    since: Option<&str>,
) -> Result<ComparedPoint, ErrorMessage> {
    let git_error = |error: GitError| of_git(&error);
    let head = git.revision(top, "HEAD^{commit}").map_err(git_error)?;
    if let Some(revision) = since {
        let commit = match git.revision(top, &format!("{revision}^{{commit}}")) {
            Ok(Some(commit)) => commit,
            Err(GitError::Missing) => return Err(of_git(&GitError::Missing)),
            Ok(None) | Err(_) => return Err(since_not_commit(revision)),
        };
        let author_time = git.author_time(top, &commit).ok();
        return Ok(ComparedPoint {
            head,
            case: Case::Since,
            commit: Some(commit),
            time: author_time,
            author_time,
            since: Some(revision.to_owned()),
        });
    }
    let Some(head_commit) = head.clone() else {
        return Ok(nothing(None, Case::NoCommit));
    };
    // The looks from the newest, without `HEAD`; their ancestors of
    // `HEAD` with a fixed number of calls. A failure skips the looks.
    let looks: Vec<_> = read_looks(kept)
        .into_iter()
        .rev()
        .filter(|look| look.commit != head_commit)
        .collect();
    let commits: Vec<&str> = looks.iter().map(|look| look.commit.as_str()).collect();
    let ancestors = git
        .ancestors_among(top, &commits, &head_commit)
        .unwrap_or_default();
    if let Some(look) = looks
        .into_iter()
        .find(|look| ancestors.contains(&look.commit))
    {
        let author_time = git.author_time(top, &look.commit).ok();
        return Ok(ComparedPoint {
            head,
            case: Case::Look,
            commit: Some(look.commit),
            time: Some(look.time),
            author_time,
            since: None,
        });
    }
    if let Some(parent) = git.revision(top, "HEAD^1^{commit}").map_err(git_error)? {
        let author_time = git.author_time(top, &parent).ok();
        return Ok(ComparedPoint {
            head,
            case: Case::Parent,
            commit: Some(parent),
            time: author_time,
            author_time,
            since: None,
        });
    }
    let case = if git.is_shallow(top).map_err(git_error)? {
        Case::Shallow
    } else {
        Case::FirstCommit
    };
    Ok(nothing(head, case))
}

#[cfg(test)]
mod tests {
    use super::point_words;

    #[test]
    fn no_person_reads_a_full_commit_number() {
        const FULL: &str = "0123456789abcdef0123456789abcdef01234567";
        let words = |name: &str| point_words(name, FULL);
        assert_eq!(words("main"), "main (0123456)");
        assert_eq!(words("HEAD~3"), "HEAD~3 (0123456)");
        assert_eq!(words("main@{yesterday}"), "main@{yesterday} (0123456)");
        for same in [FULL, &FULL.to_uppercase(), "0123456", "01234567"] {
            assert_eq!(words(same), "0123456", "{same}");
        }
        let other = "f".repeat(40);
        assert_eq!(words(&format!("{other}~2")), "fffffff~2 (0123456)");
        // A tag of a commit has another number than the commit.
        assert_eq!(words(&other), "fffffff (0123456)");
    }
}
