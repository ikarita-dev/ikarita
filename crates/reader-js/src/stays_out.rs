//! What the map says about the parts of component files that the reader
//! does not read (25b, "What stays out"; D385).

use std::collections::BTreeSet;

use ikarita_model::{NotLookedFor, Place};

use crate::apps::Source;
use crate::entries::{AUTO_IMPORTS, TEMPLATE_NAMES, entry};
use crate::parts::AppFacts;
use crate::run::Run;
use crate::scan::Repo;

/// The entries of what the reader does not read in component files (25b,
/// "What stays out"; D385): the template of a component, and the names
/// that a framework imports with no import line, at the `package.json` of
/// each Nuxt app or App with `unplugin-vue-components` or
/// `unplugin-auto-import`.
pub(crate) fn stays_out(
    repo: &Repo<'_>,
    run: &Run,
    kept: &BTreeSet<String>,
    app_facts: &[AppFacts<'_>],
) -> Vec<NotLookedFor> {
    let mut entries = Vec::new();
    if kept.iter().any(|path| crate::paths::is_component(path)) {
        entries.push(entry(TEMPLATE_NAMES, None));
    }
    for (at, app) in run.apps.list.iter().enumerate() {
        let Some(package) = repo.packages.get(app.folder.as_str()) else {
            continue;
        };
        let auto = app_facts[at].words.word == "Nuxt app"
            || ["unplugin-vue-components", "unplugin-auto-import"]
                .iter()
                .any(|name| package.names(name));
        if auto && app.source == Source::Package {
            entries.push(entry(AUTO_IMPORTS, Some(Place::file(&package.path))));
        }
    }
    entries
}
