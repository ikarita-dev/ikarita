//! What the list of the addresses of a Rust file can miss (33c): a person who reads the list must know that an address can be missing.

use std::collections::BTreeSet;

use ikarita_model::{NotFollowed, RouteGap};

use super::followed;
use crate::crates::Crate;
use crate::parts::CrateCode;

/// The ways that the reader follows in no Rust app.
const NOT_FOLLOWED: &str = "This list can miss an address. The map does not follow a layer, a job, a function that a template calls or a trait of a library.";

/// The libraries that make routes in a form that the reader does not read.
const OTHER_ROUTERS: [&str; 6] = ["actix-web", "aide", "poem", "rocket", "utoipa-axum", "warp"];

/// The words when an app has a route call that the reader does not know.
const OTHER_CALL: &str =
    " The map does not know a route call of this app: addresses can be missing.";

/// The router libraries of the crates with routes that the reader does not
/// read: most addresses of an app can be missing for them.
fn other_routers(crates: &[Crate]) -> Vec<String> {
    let with_axum = crates.iter().filter(|item| item.normal.contains("axum"));
    let used: BTreeSet<&str> = with_axum
        .flat_map(|item| {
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
pub(super) fn not_followed(crates: &[Crate], codes: &[CrateCode], other: bool) -> Vec<NotFollowed> {
    let used = other_routers(crates);
    let mut text = not_followed_text(&used);
    let mut gaps = Vec::new();
    if !used.is_empty() {
        gaps.push(RouteGap::Libraries(used));
    }
    if other {
        gaps.push(RouteGap::Call);
        text.push_str(OTHER_CALL);
    }
    let all = codes.iter().zip(followed(crates));
    all.filter(|(_, followed)| *followed)
        .map(|(code, _)| NotFollowed {
            app: code.name.clone(),
            ending: ".rs".to_owned(),
            text: text.clone(),
            gaps: gaps.clone(),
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
        assert_eq!(not_followed_text(&other_routers(&[axum])), NOT_FOLLOWED);
        let both = a_crate("app", Vec::new(), &["axum", "utoipa-axum"], &[]);
        assert!(not_followed_text(&other_routers(&[both])).ends_with(
            "The map does not read the routes of utoipa-axum: many addresses can be missing."
        ));
    }
}
