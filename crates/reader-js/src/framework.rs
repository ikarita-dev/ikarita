//! The pages and the routes of frameworks (22c, "The pages and routes of
//! frameworks"): Next.js (the app router and the pages router), Astro,
//! SvelteKit and Nuxt (25b, D384) list their pages and route handlers by
//! the names of their files, with the route path as label (D312, D313).

use std::collections::{BTreeSet, HashMap};

use ikarita_model::{EntryPoint, Interface, Listed, NotLookedFor, Page, Place};

use crate::child::Read;
use crate::entries::{NO_METHODS, entry};
use crate::paths::{extension, file_name, folders_below, in_folder, is_source};

mod path;

use path::{Router, route_path};

/// The items of one App and the entries of its route files with no
/// method that the reader can read.
#[derive(Debug, Default)]
pub(crate) struct Found {
    /// Each item with the path of its file.
    pub items: Vec<(String, Listed)>,
    pub entries: Vec<NotLookedFor>,
}

/// The methods of a pattern, each with its label, and the label of the
/// default export.
type Methods = (
    &'static [(&'static str, &'static str)],
    Option<&'static str>,
);

/// What one file of a framework gives.
struct Kind {
    pattern: &'static str,
    route: String,
    /// `None` for a page; else the methods of the pattern, each with its
    /// label, and the label of the default export.
    methods: Option<Methods>,
}

const NEXT_APP: [(&str, &str); 7] = [
    ("GET", "GET"),
    ("HEAD", "HEAD"),
    ("POST", "POST"),
    ("PUT", "PUT"),
    ("DELETE", "DELETE"),
    ("PATCH", "PATCH"),
    ("OPTIONS", "OPTIONS"),
];
const ASTRO: [(&str, &str); 12] = [
    ("GET", "GET"),
    ("POST", "POST"),
    ("PUT", "PUT"),
    ("PATCH", "PATCH"),
    ("DELETE", "DELETE"),
    ("ALL", "ANY"),
    ("get", "GET"),
    ("post", "POST"),
    ("put", "PUT"),
    ("patch", "PATCH"),
    ("del", "DELETE"),
    ("all", "ANY"),
];
const SVELTEKIT: [(&str, &str); 8] = [
    ("GET", "GET"),
    ("HEAD", "HEAD"),
    ("POST", "POST"),
    ("PUT", "PUT"),
    ("DELETE", "DELETE"),
    ("PATCH", "PATCH"),
    ("OPTIONS", "OPTIONS"),
    ("fallback", "ANY"),
];

/// The items of the App of `word` in `folder`. `pages` is the pages folder
/// of a Nuxt app (25b, "The source folder"); `files` are the files of the
/// list that the App owns; `kept` the kept code and component files;
/// `has_folder` tells whether a folder holds a file.
pub(crate) fn framework(
    word: &str,
    folder: &str,
    pages: Option<String>,
    files: &[&str],
    kept: &BTreeSet<String>,
    has_folder: &dyn Fn(&str) -> bool,
    reads: &HashMap<String, Read>,
) -> Found {
    let mut found = Found::default();
    let first = |names: [&str; 2]| {
        names
            .iter()
            .map(|name| in_folder(folder, name))
            .find(|path| has_folder(path))
    };
    let roots: Vec<(Router, String)> = match word {
        "Next.js app" => [
            first(["app", "src/app"]).map(|root| (Router::NextApp, root)),
            first(["pages", "src/pages"]).map(|root| (Router::NextPages, root)),
        ]
        .into_iter()
        .flatten()
        .collect(),
        "Astro website" => vec![(Router::Astro, in_folder(folder, "src/pages"))],
        "SvelteKit app" => vec![(Router::SvelteKit, in_folder(folder, "src/routes"))],
        "Nuxt app" => pages.map(|root| (Router::Nuxt, root)).into_iter().collect(),
        _ => return found,
    };
    for path in files {
        let Some((router, root)) = roots.iter().find(|(_, root)| {
            path.starts_with(root.as_str()) && path.as_bytes().get(root.len()) == Some(&b'/')
        }) else {
            continue;
        };
        // A left-out code or component file is no item (19b); another
        // file must not be in a left-out folder.
        let kept_file = if is_source(path) {
            kept.contains(*path)
        } else {
            folders_below(folder, path)
                .iter()
                .all(|name| !crate::leave::is_left_out_folder(name))
        };
        if !kept_file {
            continue;
        }
        let Some(kind) = kind_of(*router, root, path) else {
            continue;
        };
        add(&mut found, path, kind, reads);
    }
    found
}

/// The pattern, the route path and the methods of one file.
fn kind_of(router: Router, root: &str, path: &str) -> Option<Kind> {
    let name = file_name(path);
    let (stem, ext) = name.rsplit_once('.')?;
    let ext = extension(path).unwrap_or(ext);
    let (pattern, methods, by_folder) = match router {
        Router::NextApp => match (stem, ext) {
            ("page", "js" | "jsx" | "ts" | "tsx" | "md" | "mdx") => ("next-app-page", None, true),
            ("route", "js" | "jsx" | "ts" | "tsx") => {
                ("next-app-route", Some((&NEXT_APP[..], None)), true)
            }
            _ => return None,
        },
        Router::NextPages => {
            if !matches!(ext, "js" | "jsx" | "ts" | "tsx" | "mdx") {
                return None;
            }
            let below = path.strip_prefix(root)?.trim_start_matches('/');
            if below.starts_with("api/") {
                ("next-pages-api", Some((&[][..], Some("ANY"))), false)
            } else {
                ("next-pages-page", None, false)
            }
        }
        Router::Astro => match ext {
            "astro" | "md" | "mdx" | "html" => ("astro-page", None, false),
            "js" | "ts" => ("astro-endpoint", Some((&ASTRO[..], None)), false),
            _ => return None,
        },
        Router::Nuxt => match ext {
            "vue" | "js" | "jsx" | "ts" | "tsx" => ("nuxt-page", None, false),
            _ => return None,
        },
        Router::SvelteKit => match name {
            "+page.svelte" => ("sveltekit-page", None, true),
            "+server.js" | "+server.ts" => {
                ("sveltekit-endpoint", Some((&SVELTEKIT[..], None)), true)
            }
            _ => return None,
        },
    };
    let route = route_path(router, root, path, by_folder)?;
    Some(Kind {
        pattern,
        route,
        methods,
    })
}

/// Adds the items of one file, or the entry of a route file with no
/// method.
fn add(found: &mut Found, path: &str, kind: Kind, reads: &HashMap<String, Read>) {
    let Some((names, default)) = kind.methods else {
        found.items.push((
            path.to_owned(),
            Listed::Page(Page {
                label: kind.route,
                pattern: kind.pattern.to_owned(),
                place: Place::file(path),
            }),
        ));
        return;
    };
    let file = match reads.get(path) {
        Some(Read::File { file, .. }) => Some(file),
        _ => None,
    };
    let mut methods: Vec<(&str, u32)> = Vec::new();
    if let Some(file) = file {
        for named in &file.named {
            if let Some((_, label)) = names.iter().find(|(name, _)| *name == named.name) {
                methods.push((label, named.line));
            }
        }
        if let (Some(label), Some(line)) = (default, file.default_export) {
            methods.push((label, line));
        }
    }
    methods.sort_unstable();
    methods.dedup_by_key(|(label, _)| *label);
    if methods.is_empty() {
        found
            .entries
            .push(entry(NO_METHODS, Some(Place::file(path))));
    }
    for (method, line) in methods {
        found.items.push((
            path.to_owned(),
            Listed::Entry(EntryPoint {
                page: None,
                interface: Interface::Rest,
                label: format!("{method} {}", kind.route),
                pattern: kind.pattern.to_owned(),
                place: Place::line(path, line),
            }),
        ));
    }
}

/// The folder of the static files of a framework, which the website serves
/// at `/` (22c, "A static file"; D333). A folder that a configuration
/// changes (`publicDir` of Vite, `kit.files.assets` of SvelteKit) is not
/// read.
pub(crate) fn static_folder(word: &str) -> Option<&'static str> {
    match word {
        "Next.js app" | "Astro website" | "Nuxt app" | "React Router app" | "Vite website"
        | "Vue app" | "Svelte app" => Some("public"),
        "SvelteKit app" => Some("static"),
        _ => None,
    }
}

/// The label of an HTML page from its path in the App folder: in the
/// static folder of the framework, the path that the website serves, with
/// `/` before it (`public/help/a.html` gives `/help/a.html`); else the
/// path from the App folder (19b).
pub(crate) fn page_label(word: &str, relative: &str) -> String {
    static_folder(word)
        .and_then(|folder| relative.strip_prefix(folder)?.strip_prefix('/'))
        .map_or_else(|| relative.to_owned(), |served| format!("/{served}"))
}

#[cfg(test)]
mod tests;
