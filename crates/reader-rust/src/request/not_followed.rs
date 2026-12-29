//! What the list of the addresses of a Rust file can miss (33c): a person who reads the list must know that an address can be missing.

use std::collections::BTreeSet;

use ikarita_model::{NotFollowed, RouteGap};

use super::{followed, reached_from};
use crate::crates::Crate;
use crate::parts::CrateCode;

/// The ways that the reader follows in no Rust app.
const NOT_FOLLOWED: &str = "This list can miss an address. The map does not follow a layer, a job, a function that a template calls or a trait of a library.";

/// The libraries that make routes in a form that the reader does not read.
const OTHER_ROUTERS: [&str; 6] = ["actix-web", "aide", "poem", "rocket", "utoipa-axum", "warp"];

/// The words when an app has a route call that the reader does not know.
const OTHER_CALL: &str =
    " The map does not know a route call of this app: addresses can be missing.";

/// The crates of the apps of one crate: the ones that it uses or that use it.
/// Another app of the workspace says nothing about it.
fn of_app(crates: &[Crate], at: usize) -> Vec<bool> {
    let used = reached_from(crates, vec![at]);
    (0..crates.len())
        .map(|own| used[own] || reached_from(crates, vec![own])[at])
        .collect()
}

/// The router libraries that the reader does not read, of these crates: most
/// addresses of an app can be missing for them.
fn other_routers(crates: &[Crate], mine: &[bool]) -> Vec<String> {
    let used: BTreeSet<&str> = crates
        .iter()
        .zip(mine)
        .filter(|(item, mine)| **mine && item.normal.contains("axum"))
        .flat_map(|(item, _)| {
            OTHER_ROUTERS
                .into_iter()
                .filter(|name| item.normal.contains(*name))
        })
        .collect();
    used.into_iter().map(str::to_owned).collect()
}

/// The crate that holds a file: the one with the deepest folder.
fn crate_of(crates: &[Crate], path: &str) -> Option<usize> {
    let holds = |folder: &str| {
        let rest = path.strip_prefix(folder);
        folder.is_empty() || rest.is_some_and(|rest| rest.starts_with('/'))
    };
    let all = crates.iter().enumerate();
    let all = all.filter(|(_, item)| holds(&item.folder));
    all.max_by_key(|(_, item)| item.folder.len())
        .map(|(at, _)| at)
}

/// True for a file of these crates.
fn is_in(crates: &[Crate], mine: &[bool], path: &str) -> bool {
    crate_of(crates, path).is_some_and(|at| mine[at])
}

/// The words of `NOT_FOLLOWED`, with these libraries.
fn not_followed_text(used: &[String]) -> String {
    if used.is_empty() {
        return NOT_FOLLOWED.to_owned();
    }
    format!(
        "{NOT_FOLLOWED} The map does not read the routes of {}: many addresses can be missing.",
        used.join(" and ")
    )
}

/// The words for each crate that the reader follows: also a library, whose
/// code the routes of another crate reach. `other` has the files with a route
/// call that the reader does not know.
pub(super) fn not_followed(
    crates: &[Crate],
    codes: &[CrateCode],
    other: &BTreeSet<&str>,
) -> Vec<NotFollowed> {
    let all = codes.iter().zip(followed(crates)).enumerate();
    all.filter(|(_, (_, followed))| *followed)
        .map(|(at, (code, _))| {
            let mine = of_app(crates, at);
            let used = other_routers(crates, &mine);
            let mut text = not_followed_text(&used);
            let mut gaps = Vec::new();
            if !used.is_empty() {
                gaps.push(RouteGap::Libraries(used));
            }
            if other.iter().any(|path| is_in(crates, &mine, path)) {
                gaps.push(RouteGap::Call);
                text.push_str(OTHER_CALL);
            }
            NotFollowed {
                app: code.name.clone(),
                ending: ".rs".to_owned(),
                text,
                gaps,
                unread: Vec::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{NOT_FOLLOWED, crate_of, is_in, not_followed_text, of_app, other_routers};
    use crate::uses::tests::a_crate;

    #[test]
    fn the_sentence_names_a_router_library_that_the_reader_does_not_read() {
        let axum = a_crate("app", Vec::new(), &["axum"], &[]);
        assert_eq!(
            not_followed_text(&other_routers(&[axum], &[true])),
            NOT_FOLLOWED
        );
        let both = a_crate("app", Vec::new(), &["axum", "utoipa-axum"], &[]);
        assert!(
            not_followed_text(&other_routers(&[both], &[true])).ends_with(
                "The map does not read the routes of utoipa-axum: many addresses can be missing."
            )
        );
    }

    /// `more are not read` must not be at an app whose routes are all read.
    #[test]
    fn the_library_of_one_app_says_nothing_about_another_app() {
        let crates = [
            a_crate("server", Vec::new(), &["aide", "axum"], &["types", "api"]),
            a_crate("bridge", Vec::new(), &["axum"], &["types"]),
            a_crate("types", Vec::new(), &[], &[]),
            a_crate("api", Vec::new(), &["axum"], &[]),
            a_crate("main", Vec::new(), &[], &["server"]),
        ];
        let has = |at: usize| !other_routers(&crates, &of_app(&crates, at)).is_empty();
        let of_server = [true, false, true, true, true];
        assert_eq!([0, 1, 2, 3, 4].map(has), of_server);
        // The same for a route call that the reader does not know.
        let has = |at: usize| is_in(&crates, &of_app(&crates, at), "server/src/routes.rs");
        assert_eq!([0, 1, 2, 3, 4].map(has), of_server);
    }

    #[test]
    fn a_file_is_in_the_crate_with_the_deepest_folder() {
        let mut crates = ["", "app", "app/api", "app2"]
            .map(|folder| a_crate(folder, Vec::new(), &["axum"], &[]))
            .to_vec();
        let at = |path: &str| crate_of(&crates, path);
        assert_eq!(at("app/api/src/lib.rs"), Some(2));
        assert_eq!(at("app/apis.rs"), Some(1));
        assert_eq!(at("build.rs"), Some(0));
        crates.remove(0);
        assert_eq!(crate_of(&crates, "build.rs"), None);
    }
}
