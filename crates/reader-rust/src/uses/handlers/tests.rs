use std::collections::BTreeSet;

use ikarita_model::{CrateKey, Facts};

use super::handler_owners;
use crate::crates::Crate;
use crate::parts::{CrateCode, TreeFiles, add_crate};
use crate::patterns::{self, move_routes};
use crate::source::Sources;
use crate::uses::tests::{a_crate, target};

/// The routes of each part, as `<part> <label>`, through the flow of the
/// reader: the parts, the patterns, then the owner by handler.
fn routes(crates: &[Crate], texts: &[(&str, &str)]) -> Vec<String> {
    let set: BTreeSet<String> = texts.iter().map(|(path, _)| (*path).to_owned()).collect();
    let read = |_: &str| None;
    let files = TreeFiles {
        set: &set,
        read: &read,
    };
    let mut sources = Sources::new(std::path::PathBuf::from("/nonexistent"));
    let mut facts = Facts::default();
    let mut codes: Vec<CrateCode> = Vec::new();
    let mut handlers = Vec::new();
    for item in crates {
        let key = CrateKey::new(&item.package);
        let first = facts.parts.len();
        sources.summarize(patterns::used(item));
        for (path, text) in texts {
            if path.starts_with(&format!("{}/", item.folder)) {
                sources.insert_text(path, text);
            }
        }
        let code = add_crate(item, &key, &files, &mut sources, &mut facts).expect("names");
        let parts = facts.parts.get_mut(first..).unwrap_or_default();
        let (_, routes) = patterns::apply(item, &code, &mut sources, parts);
        sources.summarize(Vec::new());
        handlers.extend(routes.into_iter().map(|route| (codes.len(), route)));
        codes.push(code);
    }
    let owners = handler_owners(crates, &codes, &handlers);
    move_routes(&mut facts.parts, handlers, owners);
    let mut lines: Vec<String> = facts
        .parts
        .iter()
        .flat_map(|part| {
            part.entry_points
                .iter()
                .filter(|entry| entry.pattern == "worker-router")
                .map(|entry| format!("{} {}", part.name, entry.label))
        })
        .collect();
    lines.sort();
    lines
}

const LIB: &str = "mod items;
mod admin;
use items::create;
pub use items::list as listed;
fn health() {}
fn fetch() {
    Router::new()
        .get_async(\"/a\", items::list)
        .post_async(\"/b\", create)
        .get(\"/c\", |_, _| Response::empty())
        .on_async(\"/d\", health)
        .get(\"/e\", core::api::list)
        .get(\"/f\", crate::listed)
        .get(\"/g\", self::items::show)
        .run(req, env);
}
";

#[test]
fn a_route_belongs_to_the_module_of_its_handler_in_the_same_crate() {
    let crates = vec![
        a_crate(
            "app",
            vec![target("app", "app/src/lib.rs", true)],
            &["worker"],
            &["core"],
        ),
        a_crate(
            "core",
            vec![target("core", "core/src/lib.rs", true)],
            &[],
            &[],
        ),
    ];
    let admin = "fn add(r: Router<()>) -> Router<()> { r.get(\"/admin\", show) }\nfn routes() { Router::new().get(\"/inside\", super::items::show); }\n";
    let lines = routes(
        &crates,
        &[
            ("app/src/lib.rs", LIB),
            (
                "app/src/items.rs",
                "pub fn list() {}\npub fn create() {}\npub fn show() {}\n",
            ),
            ("app/src/admin.rs", admin),
            ("core/src/lib.rs", "pub mod api;\n"),
            ("core/src/api.rs", "pub fn list() {}\n"),
        ],
    );
    assert_eq!(
        lines,
        [
            // A closure, a function of the same module, a function of
            // another crate and a re-export stay with the part of the call.
            "crate:app ANY /d",
            "crate:app GET /c",
            "crate:app GET /e",
            "crate:app GET /f",
            "module:app::items GET /a",
            "module:app::items GET /g",
            "module:app::items GET /inside",
            "module:app::items POST /b",
        ]
    );
}

#[test]
fn a_route_in_the_root_of_a_binary_moves_from_the_binary() {
    let crates = vec![a_crate(
        "app",
        vec![
            target("app", "app/src/lib.rs", true),
            target("app", "app/src/main.rs", false),
        ],
        &["worker"],
        &[],
    )];
    let main = "use app::items;\nfn main() { Router::new().get(\"/x\", items::list).get(\"/y\", local).run(req, env); }\nfn local() {}\n";
    let lines = routes(
        &crates,
        &[
            ("app/src/lib.rs", "pub mod items;\n"),
            ("app/src/items.rs", "pub fn list() {}\n"),
            ("app/src/main.rs", main),
        ],
    );
    assert_eq!(
        lines,
        ["binary:app/src/main.rs GET /y", "module:app::items GET /x"]
    );
}
