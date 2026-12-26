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

/// The router libraries that the reader does not read, of the crates with
/// routes that one crate uses or that use it: most addresses of an app can
/// be missing for them. Another app of the workspace says nothing about it.
fn other_routers(crates: &[Crate], at: usize) -> Vec<String> {
    let mine = reached_from(crates, vec![at]);
    let used: BTreeSet<&str> = crates
        .iter()
        .enumerate()
        .filter(|(_, item)| item.normal.contains("axum"))
        .filter(|(own, _)| mine[*own] || reached_from(crates, vec![*own])[at])
        .flat_map(|(_, item)| {
            OTHER_ROUTERS
                .into_iter()
                .filter(|name| item.normal.contains(*name))
        })
        .collect();
    used.into_iter().map(str::to_owned).collect()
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
/// code the routes of another crate reach.
pub(super) fn not_followed(crates: &[Crate], codes: &[CrateCode]) -> Vec<NotFollowed> {
    let all = codes.iter().zip(followed(crates)).enumerate();
    all.filter(|(_, (_, followed))| *followed)
        .map(|(at, (code, _))| {
            let used = other_routers(crates, at);
            NotFollowed {
                app: code.name.clone(),
                ending: ".rs".to_owned(),
                text: not_followed_text(&used),
                gaps: match used.is_empty() {
                    true => Vec::new(),
                    false => vec![RouteGap::Libraries(used)],
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{NOT_FOLLOWED, not_followed_text, other_routers};
    use crate::uses::tests::a_crate;

    #[test]
    fn the_sentence_names_a_router_library_that_the_reader_does_not_read() {
        let axum = a_crate("app", Vec::new(), &["axum"], &[]);
        assert_eq!(not_followed_text(&other_routers(&[axum], 0)), NOT_FOLLOWED);
        let both = a_crate("app", Vec::new(), &["axum", "utoipa-axum"], &[]);
        assert!(not_followed_text(&other_routers(&[both], 0)).ends_with(
            "The map does not read the routes of utoipa-axum: many addresses can be missing."
        ));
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
        let has = |at: usize| !other_routers(&crates, at).is_empty();
        assert_eq!([0, 1, 2, 3, 4].map(has), [true, false, true, true, true]);
    }
}
