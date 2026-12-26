//! The fixed entries of what the Rust reader did not look for (04d): the
//! entries of "a crate exists" and of "a crate uses X". The entries of
//! each case are given where the case is found.

use ikarita_model::NotLookedFor;

use crate::crates::Crate;

/// The entries when the reader found at least one crate.
const CRATE_EXISTS: [&str; 5] = [
    "calls through a trait",
    "Rust relations through a re-export, a glob import or a method call",
    "which Rust code a cfg condition or a feature turns off",
    "Rust code inside macro calls",
    "static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir",
];

/// The libraries of the path of a request that the reader does not read
/// yet (33c).
const OTHER_AXUM: &str = "Axum routes of utoipa-axum, and of TypedPath in axum-extra";
const OTHER_ROUTES: &str = "Rust routes of actix-web, Rocket, Warp and Poem";
const OTHER_TABLES: &str = "tables of Diesel and SeaORM";
const OTHER_TEMPLATES: &str = "Rust templates of a library other than askama";

/// The entries when a crate has a normal dependency on the library.
const CRATE_USES: [(&str, &str); 19] = [
    ("axum", "Axum routes from .route_service and .nest_service"),
    ("axum", "checks that a layer does before an Axum handler"),
    ("utoipa-axum", OTHER_AXUM),
    ("axum-extra", OTHER_AXUM),
    ("actix-web", OTHER_ROUTES),
    ("rocket", OTHER_ROUTES),
    ("warp", OTHER_ROUTES),
    ("poem", OTHER_ROUTES),
    ("diesel", OTHER_TABLES),
    ("sea-orm", OTHER_TABLES),
    ("minijinja", OTHER_TEMPLATES),
    ("tera", OTHER_TEMPLATES),
    ("maud", OTHER_TEMPLATES),
    ("handlebars", OTHER_TEMPLATES),
    ("leptos", OTHER_TEMPLATES),
    ("rinja", OTHER_TEMPLATES),
    (
        "worker",
        "worker::Router routes that are not in one chain from Router::new",
    ),
    ("clap", "clap commands made with the builder API"),
    ("tauri", "whether a Tauri command is registered"),
];

/// The fixed entries for these crates, with no place.
pub(crate) fn fixed_entries(crates: &[Crate]) -> Vec<NotLookedFor> {
    if crates.is_empty() {
        return Vec::new();
    }
    let used = CRATE_USES
        .iter()
        .filter(|(library, _)| crates.iter().any(|item| item.normal.contains(*library)))
        .map(|(_, text)| *text);
    CRATE_EXISTS
        .iter()
        .copied()
        .chain(used)
        .map(|text| NotLookedFor {
            text: text.to_owned(),
            place: None,
        })
        .collect()
}

/// Each fixed text of `notLookedFor` that the Rust reader can give (09c):
/// a test checks that each one is safe as markdown.
#[must_use]
pub fn not_looked_for_texts() -> Vec<String> {
    let fixed = [
        crate::uses::NOT_LITERAL,
        crate::packages::NO_ENGINE,
        crate::packages::ENV_DYNAMIC,
        ikarita_model::HOST_NOT_FIXED,
        ikarita_model::FOLDER_NOT_FIXED,
        ikarita_model::SERVED_NOT_FIXED,
        ikarita_model::SERVED_NOT_HERE,
        ikarita_model::SERVED_WITH_CODE,
        ikarita_model::TWO_FOLDERS,
        crate::copies::COPIES,
        crate::crates::ROOT_NOT_IN_TREE,
        crate::workspaces::NOT_INCLUDED,
        crate::workspaces::UNREADABLE,
        crate::workspaces::TEMPLATE,
        crate::workspaces::NO_MEMBER,
        crate::workspaces::NO_FOLDER,
        crate::workspaces::NO_WORKSPACE,
        crate::walk::NO_FILE,
        crate::walk::SECOND_ITEM,
        crate::parts::SYNTAX_ERROR,
        crate::parts::OVER_A_LIMIT,
        crate::code::OVER_PATHS,
        crate::request::NOT_LITERAL,
        crate::request::UNREADABLE,
        crate::request::OTHER,
        crate::request::PASSED,
        crate::request::SWITCHED,
        crate::request::OVER_STEPS,
        crate::request::OPEN_TABLE,
        crate::patterns::worker_router::NOT_LITERAL,
        crate::patterns::clap::walk::NOT_FOUND,
    ];
    CRATE_EXISTS
        .iter()
        .copied()
        .chain(CRATE_USES.iter().map(|(_, text)| *text))
        .chain(fixed)
        .map(str::to_owned)
        .chain(
            crate::patterns::PATTERNS
                .iter()
                .map(|pattern| pattern.id())
                .chain([crate::request::PATTERN])
                .map(ikarita_model::over_the_limit),
        )
        .collect()
}

#[cfg(test)]
mod tests;
