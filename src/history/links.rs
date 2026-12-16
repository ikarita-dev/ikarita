//! The links to the code (12e, "A place in the code"): the two checked
//! names of the remote `origin`, the base addresses `now` and `before`,
//! and the files of the map of now that are not committed. No network.
//!
//! The tool never copies the address of the remote: it keeps only the
//! owner and the name of an address of one of the three forms of GitHub,
//! and writes them in the one fixed form of step 3 (14a, "What a snapshot
//! must never hold", 5). A failed git call gives null, never an error:
//! the links never stop `open` or `share`.

use std::collections::BTreeSet;

use ikarita_git::StatusEntry;
use ikarita_model::Map;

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

/// The path of each place that the page can draw as a place of the map
/// of now (12e, "A place in the code"): the code of a part, its entry
/// points and its pages, the places of the relations, and the places of
/// `notLookedFor`.
#[must_use]
pub fn place_paths(map: &Map) -> BTreeSet<&str> {
    let parts = map.parts.iter().flat_map(|part| {
        std::iter::once(&part.code)
            .chain(part.entry_points.iter().map(|entry| &entry.place))
            .chain(part.pages.iter().map(|page| &page.place))
    });
    let relations = map
        .relations
        .iter()
        .flat_map(|relation| relation.found.iter().map(|found| &found.place));
    let not_looked_for = map
        .not_looked_for
        .iter()
        .filter_map(|entry| entry.place.as_ref());
    parts
        .chain(relations)
        .chain(not_looked_for)
        .map(|place| place.path.as_str())
        .collect()
}

/// The paths of the `git status` call of "Now" (13a), both paths of a
/// rename, that are also the path of a place of the map of now (`places`),
/// in byte order, each one time (12e, step 5). A path that the map does
/// not name is never in the snapshot (14a, "What a snapshot must never
/// hold", 7).
#[must_use]
pub fn not_committed(status: &[StatusEntry], places: &BTreeSet<&str>) -> Vec<String> {
    let mut paths: Vec<String> = status
        .iter()
        .flat_map(|entry| std::iter::once(&entry.path).chain(entry.old.as_ref()))
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .filter(|path| places.contains(path.as_str()))
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

impl History<'_> {
    /// The links to the code (12e): `head` is the full commit of `HEAD`,
    /// `before` the commit of the compared point, `status` the list of
    /// `uncommitted`, `now` the map of now.
    #[must_use]
    pub fn code_links(
        &self,
        head: Option<&str>,
        before: Option<&str>,
        status: &[StatusEntry],
        now: &Map,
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
            not_committed: not_committed(status, &place_paths(now)),
        }
    }
}

#[cfg(test)]
mod tests {
    use ikarita_git::StatusEntry;
    use ikarita_model::{Map, NotLookedFor, Place};

    use super::{github_names, not_committed, place_paths};

    fn entry(path: &str, old: Option<&str>) -> StatusEntry {
        StatusEntry {
            index: b'R',
            worktree: b' ',
            path: path.as_bytes().to_vec(),
            old: old.map(|old| old.as_bytes().to_vec()),
        }
    }

    /// Each kind of place of the map of now names a path of
    /// `notCommitted`; a path that no place names is never in it (12e,
    /// step 5; 14a, "What a snapshot must never hold", 7).
    #[test]
    fn not_committed_holds_only_the_paths_of_the_places_of_the_map() {
        let text = include_str!("../../testdata/examples/example-shop/expected/map.json");
        let mut map = Map::from_json(text).expect("the map of example-shop");
        let admin = map
            .parts
            .iter_mut()
            .find(|part| !part.pages.is_empty())
            .expect("a part with pages");
        admin.pages[0].place = Place::line("only/page.html", 3);
        map.not_looked_for.push(NotLookedFor {
            text: "Code that the map did not look for".to_owned(),
            place: Some(Place::file("only/not-looked-for.go")),
        });
        let places = place_paths(&map);
        let status = [
            // The code of a part, then a page, then a place of `notLookedFor`.
            entry("crates/shop-core/src/money.rs", None),
            entry("only/page.html", None),
            entry("only/not-looked-for.go", None),
            // Only the place of a relation, then only an entry point.
            entry("crates/shop-api/Cargo.toml", None),
            entry("crates/shop-admin/src/main.rs", None),
            // A rename: the old path is a place, the new one is not.
            entry(
                "crates/shop-core/src/coins.rs",
                Some("crates/shop-core/src/stock.rs"),
            ),
            // Two times the same path, then paths that the map does not name.
            entry("crates/shop-core/src/money.rs", None),
            entry("hr/salary.xlsx", None),
            entry("crates/shop-core/src/lib.rs.new", None),
        ];
        assert_eq!(
            not_committed(&status, &places),
            [
                "crates/shop-admin/src/main.rs",
                "crates/shop-api/Cargo.toml",
                "crates/shop-core/src/money.rs",
                "crates/shop-core/src/stock.rs",
                "only/not-looked-for.go",
                "only/page.html",
            ]
        );
    }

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
