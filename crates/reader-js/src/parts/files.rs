//! The helpers of the file parts: the word of a file, the files that a
//! framework owns, and the handlers of a Worker (19b, 22c, 21c, 25a).

use std::collections::HashMap;

use ikarita_model::{EntryPoint, Interface, Place};

use super::AppFacts;
use crate::apps::{Apps, Owner};
use crate::child::Read;
use crate::paths::is_typescript;
use crate::scan::Repo;

/// The word of a file part other than `JavaScript file` (19b, 25a):
/// TypeScript, or the word of the framework of a component file (D379).
pub(super) fn file_word(path: &str) -> Option<&'static str> {
    match crate::paths::extension(path)? {
        "vue" => Some("Vue component"),
        "svelte" => Some("Svelte component"),
        "astro" => Some("Astro component"),
        _ if is_typescript(path) => Some("TypeScript file"),
        _ => None,
    }
}

/// The files of the list that each App of a framework owns (22c); none
/// for the other Apps.
pub(super) fn framework_files<'r>(
    repo: &Repo<'r>,
    apps: &Apps,
    facts: &[AppFacts<'_>],
) -> Vec<Vec<&'r str>> {
    let mut owned: Vec<Vec<&str>> = vec![Vec::new(); apps.list.len()];
    let framework = |at: usize| {
        matches!(
            facts[at].words.word,
            "Next.js app" | "Astro website" | "SvelteKit app" | "Nuxt app"
        )
    };
    if !(0..apps.list.len()).any(framework) {
        return owned;
    }
    for path in repo.files {
        if crate::paths::is_skipped(path) {
            continue;
        }
        if let Owner::App(at) = apps.owner(repo, path)
            && framework(at)
        {
            owned[at].push(path.as_str());
        }
    }
    owned
}

/// The entry points of the handlers of a file that is the `main` of a
/// Wrangler file (21c, the pattern `js-worker-handler`).
pub(super) fn handlers(
    repo: &Repo<'_>,
    path: &str,
    reads: &HashMap<String, Read>,
) -> Vec<EntryPoint> {
    let main = repo
        .workers
        .iter()
        .any(|w| w.mains.iter().any(|m| m == path));
    let Some(Read::File { file, .. }) = reads.get(path).filter(|_| main) else {
        return Vec::new();
    };
    file.handlers
        .iter()
        .map(|handler| EntryPoint {
            page: None,
            interface: Interface::Worker,
            label: handler.name.clone(),
            pattern: "js-worker-handler".to_owned(),
            place: Place::line(path, handler.line),
        })
        .collect()
}
