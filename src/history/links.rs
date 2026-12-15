//! The links to the code (12e, "A place in the code"): the two checked
//! names of the remote `origin`, the base addresses `now` and `before`,
//! and the files that are not committed. No network.
//!
//! The tool never copies the address of the remote: it keeps only the
//! owner and the name of an address of one of the three forms of GitHub,
//! and writes them in the one fixed form of step 3 (14a, "What a snapshot
//! must never hold", 5). A failed git call gives null, never an error:
//! the links never stop `open` or `share`.

use ikarita_git::StatusEntry;

use super::History;
use crate::snapshot::CodeLinks;

/// The three accepted forms of the address, before `<owner>/<name>`.
const FORMS: [&str; 3] = [
    "https://github.com/",
    "ssh://git@github.com/",
    "git@github.com:",
];

/// True for a name of `[A-Za-z0-9._-]+`.
fn checked(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

/// The owner and the name of an address of `origin` (12e, step 2): one of
/// the three forms, with an optional `.git` and an optional `/` at the
/// end. Each other form gives none: another host, a user name or a
/// password, a port, more names in the path.
#[must_use]
pub fn github_names(address: &str) -> Option<(String, String)> {
    let rest = FORMS.iter().find_map(|form| address.strip_prefix(form))?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let (owner, name) = rest.split_once('/')?;
    (checked(owner) && checked(name)).then(|| (owner.to_owned(), name.to_owned()))
}

/// The base address of a commit (12e, step 3), with the checked names.
fn base(names: &(String, String), commit: &str) -> String {
    format!("https://github.com/{}/{}/blob/{commit}/", names.0, names.1)
}

/// The paths of the `git status` call of "Now" (13a), both paths of a
/// rename, in byte order, each one time (12e, step 5).
#[must_use]
pub fn not_committed(status: &[StatusEntry]) -> Vec<String> {
    let mut paths: Vec<String> = status
        .iter()
        .flat_map(|entry| std::iter::once(&entry.path).chain(entry.old.as_ref()))
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

impl History<'_> {
    /// The committer time of a commit, in seconds since 1970 (14a,
    /// `commit.date`); none when git does not give it.
    #[must_use]
    pub fn committer_time(&self, commit: &str) -> Option<i64> {
        self.git.committer_time(self.top, commit).ok()
    }

    /// The links to the code (12e): `head` is the full commit of `HEAD`,
    /// `before` the commit of the compared point, `status` the list of
    /// `uncommitted`.
    #[must_use]
    pub fn code_links(
        &self,
        head: Option<&str>,
        before: Option<&str>,
        status: &[StatusEntry],
    ) -> CodeLinks {
        let names = match self.git.origin_address(self.top) {
            Ok(Some(address)) => github_names(&address),
            _ => None,
        };
        let link = |commit: Option<&str>| -> Option<String> {
            let names = names.as_ref()?;
            let commit = commit?;
            // A commit of 64 digits gives null: GitHub has no such commit.
            let sha1 = commit.len() == 40
                && commit
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
            let on_origin = sha1 && self.git.origin_contains(self.top, commit) == Ok(true);
            on_origin.then(|| base(names, commit))
        };
        CodeLinks {
            now: link(head),
            before: link(before),
            not_committed: not_committed(status),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::github_names;

    #[test]
    fn only_the_three_forms_of_github_give_the_names() {
        let names = Some(("example-org".to_owned(), "example.shop_2".to_owned()));
        for address in [
            "https://github.com/example-org/example.shop_2",
            "https://github.com/example-org/example.shop_2.git",
            "https://github.com/example-org/example.shop_2/",
            "https://github.com/example-org/example.shop_2.git/",
            "ssh://git@github.com/example-org/example.shop_2.git",
            "git@github.com:example-org/example.shop_2.git",
        ] {
            assert_eq!(github_names(address), names, "{address}");
        }
        for address in [
            "https://user:secret@github.com/example-org/x.git",
            "https://token@github.com/example-org/x.git",
            "https://github.com:443/example-org/x.git",
            "ssh://git@github.com:22/example-org/x.git",
            "https://gitlab.com/example-org/x.git",
            "git@example.invalid:example-org/x.git",
            "https://github.com/example-org/x/y",
            "https://github.com/example-org",
            "https://github.com/example-org/.git",
            "https://github.com/example org/x",
            "https://github.com/example-org/x?y",
            "https://github.com/example-org/x#y",
            "http://github.com/example-org/x",
            "HTTPS://GITHUB.COM/example-org/x",
            "file:///srv/x.git",
            "/srv/x.git",
            "",
        ] {
            assert_eq!(github_names(address), None, "{address}");
        }
    }
}
