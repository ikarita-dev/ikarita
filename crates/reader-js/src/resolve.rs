//! How a module name finds a file (19c, "How a module name finds a
//! file"; D224): the first step that applies decides. The reader never
//! guesses: a name gives one file, an App, or an honest entry.

use std::collections::HashMap;

use crate::alias::{Alias, Aliases};
use crate::apps::{Apps, Owner, Source};
use crate::importmap::{Importmap, Pinned};
use crate::paths::{at_or_below, folder_of, in_folder, is_source, join, upward};
use crate::scan::Repo;
use crate::tsconfig::{Configs, split_package};

/// The modules that Node.js has (19c, step 7).
const NODE: [&str; 46] = [
    "assert",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "domain",
    "events",
    "fs",
    "http",
    "http2",
    "https",
    "inspector",
    "module",
    "net",
    "os",
    "path",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "repl",
    "stream",
    "string_decoder",
    "sys",
    "timers",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
    "test",
    "sqlite",
    "sea",
    "inspector/promises",
];

/// The starts of an address or a module of a system (19c, step 2).
const SYSTEM: [&str; 8] = [
    "node:",
    "bun:",
    "cloudflare:",
    "npm:",
    "jsr:",
    "data:",
    "virtual:",
    "astro:",
];

/// What a module name gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// A code file of the list: a relation when it is kept.
    File(String),
    /// An App, when only its package is known.
    App(usize),
    /// No relation and no entry: CSS, JSON, a picture, a third party, a
    /// module of the system.
    Nothing,
    NotHeld,
    Leaves,
    Undeclared(String),
    Twin,
}

/// The resolution of the module names of one run.
pub(crate) struct Resolver<'a, 'r, 'b> {
    pub repo: &'a Repo<'r>,
    pub apps: &'a Apps,
    pub configs: &'a mut Configs<'r, 'b>,
    /// True for a code file that the path leaves out.
    pub left: &'a dyn Fn(&str) -> bool,
    names: HashMap<String, Vec<usize>>,
    /// The aliases of each App (D381).
    aliases: Vec<Aliases>,
    /// The import map of each App: the folder of the Rails app whose
    /// `app/javascript` is in the App, and its pins (27e, D420).
    importmaps: Vec<Option<(&'a str, &'a Importmap)>>,
}

/// The import map of the deepest Rails app whose `app/javascript` is in
/// the folder (27e, D420).
pub(crate) fn importmap_of<'a>(
    repo: &'a Repo<'_>,
    folder: &str,
) -> Option<(&'a str, &'a Importmap)> {
    repo.importmaps
        .iter()
        .filter(|(rails, map)| at_or_below(folder, &in_folder(rails, map.source.code())))
        .max_by_key(|(rails, _)| rails.len())
        .map(|(rails, map)| (rails.as_str(), map))
}

/// The file of a path P (19c, "The file of a path"): the first that is in
/// the list.
pub(crate) fn file_of(repo: &Repo<'_>, path: &str) -> Option<String> {
    let mut tries: Vec<String> = Vec::new();
    for (end, others) in [
        (".js", &[".ts", ".tsx", ".d.ts"][..]),
        (".jsx", &[".tsx", ".d.ts"][..]),
        (".mjs", &[".mts", ".d.mts"][..]),
        (".cjs", &[".cts", ".d.cts"][..]),
    ] {
        if let Some(stem) = path.strip_suffix(end) {
            tries.extend(others.iter().map(|other| format!("{stem}{other}")));
        }
    }
    tries.push(path.to_owned());
    if path != "." {
        for extension in [
            ".ts", ".tsx", ".d.ts", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".json",
        ] {
            tries.push(format!("{path}{extension}"));
        }
    }
    for name in [
        "index.ts",
        "index.tsx",
        "index.d.ts",
        "index.mts",
        "index.cts",
        "index.js",
        "index.jsx",
        "index.mjs",
        "index.cjs",
    ] {
        tries.push(in_folder(path, name));
    }
    // Vue CLI and Nuxt 2 find `./Cart` as `./Cart.vue` (D380): the last
    // tries, after each other try failed.
    if path != "." {
        tries.push(format!("{path}.vue"));
    }
    tries.push(in_folder(path, "index.vue"));
    tries.into_iter().find(|path| repo.has(path))
}

/// What a found file gives: a code file or a component file is a file
/// (D380).
fn kind_of(path: String) -> Target {
    if is_source(&path) {
        Target::File(path)
    } else {
        Target::Nothing
    }
}

impl<'a, 'r, 'b> Resolver<'a, 'r, 'b> {
    pub(crate) fn new(
        repo: &'a Repo<'r>,
        apps: &'a Apps,
        configs: &'a mut Configs<'r, 'b>,
        left: &'a dyn Fn(&str) -> bool,
    ) -> Self {
        let mut names: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, app) in apps.list.iter().enumerate() {
            let name = (app.source == Source::Package)
                .then(|| repo.packages.get(app.folder.as_str()))
                .flatten()
                .and_then(|package| package.name.clone());
            if let Some(name) = name {
                names.entry(name).or_default().push(at);
            }
        }
        let aliases = apps.list.iter().map(|app| Aliases::of(repo, app)).collect();
        let importmaps = apps
            .list
            .iter()
            .map(|app| importmap_of(repo, &app.folder))
            .collect();
        Resolver {
            repo,
            apps,
            configs,
            left,
            names,
            aliases,
            importmaps,
        }
    }

    /// The App that has the package name, or `None`; `Err` when two have it.
    pub(crate) fn app_named(&self, name: &str) -> Result<Option<usize>, ()> {
        match self.names.get(name).map(Vec::as_slice) {
            None | Some([]) => Ok(None),
            Some([one]) => Ok(Some(*one)),
            Some(_) => Err(()),
        }
    }

    /// The file of the content collections of an Astro website (28a, D542):
    /// Astro makes the module `astro:content` from it.
    fn astro_content(&self, from: &str) -> Target {
        let Owner::App(at) = self.apps.owner(self.repo, from) else {
            return Target::Nothing;
        };
        ["src/content.config", "src/content/config"]
            .iter()
            .flat_map(|name| ["ts", "mts", "js", "mjs"].map(|end| format!("{name}.{end}")))
            .map(|name| in_folder(&self.apps.list[at].folder, &name))
            .find(|path| self.repo.has(path))
            .map_or(Target::Nothing, Target::File)
    }

    /// The target of the module name `name` in the file `from`.
    pub(crate) fn resolve(&mut self, from: &str, name: &str) -> Target {
        let name = name.split('?').next().unwrap_or(name);
        let folder = folder_of(from);
        if name == "." || name == ".." || name.starts_with("./") || name.starts_with("../") {
            return match join(folder, name) {
                None => Target::Leaves,
                Some(path) => file_of(self.repo, &path).map_or(Target::NotHeld, kind_of),
            };
        }
        if name == "astro:content" {
            return self.astro_content(from);
        }
        if name.contains("://") || SYSTEM.iter().any(|start| name.starts_with(start)) {
            return Target::Nothing;
        }
        let own = match self.apps.owner(self.repo, from) {
            Owner::App(at) => Some(at),
            _ => None,
        };
        if let Some(rest) = name.strip_prefix('/') {
            let base = own.map_or(".", |at| self.apps.list[at].folder.as_str());
            let Some(path) = join(base, rest) else {
                return Target::Leaves;
            };
            let public = join(&in_folder(base, "public"), rest);
            return file_of(self.repo, &path)
                .or_else(|| public.and_then(|p| file_of(self.repo, &p)))
                .map_or(Target::NotHeld, kind_of);
        }
        if name.starts_with('#') {
            let framework = own.is_some_and(|at| self.aliases[at].hash_is_framework());
            return self.hash(folder, name, framework);
        }
        let mut matched = false;
        if let Some(config) = self.configs.of(folder) {
            if let Some((paths, base)) = &config.paths
                && let Some(targets) = paths.find(name)
            {
                matched = true;
                for target in targets {
                    if let Some(found) = join(base, &target).and_then(|p| file_of(self.repo, &p)) {
                        return kind_of(found);
                    }
                }
            }
            if let Some(found) = config
                .base_url
                .as_ref()
                .and_then(|base| join(base, name))
                .and_then(|p| file_of(self.repo, &p))
            {
                return kind_of(found);
            }
        }
        let alias = own.and_then(|at| self.aliases[at].find(name));
        match alias {
            Some(_) if matched => {}
            Some(Alias::Path(path)) => {
                return file_of(self.repo, &path).map_or(Target::NotHeld, kind_of);
            }
            Some(Alias::Leaves) => return Target::Leaves,
            Some(Alias::Framework) => return Target::Nothing,
            None => {}
        }
        // The pins of `config/importmap.rb` (27e, D420): after `paths`.
        if let Some((rails, map)) = own.and_then(|at| self.importmaps[at]) {
            let repo = self.repo;
            match map.find(rails, name, &|path| file_of(repo, path).is_some()) {
                Some(Pinned::Path(path)) => {
                    return file_of(repo, &path).map_or(Target::NotHeld, kind_of);
                }
                Some(Pinned::Package) => return Target::Nothing,
                None => {}
            }
        }
        let (package, rest) = split_package(name);
        match self.app_named(package) {
            Err(()) => return Target::Twin,
            Ok(Some(app)) => return self.in_app(app, rest, own),
            Ok(None) => {}
        }
        let bare = package.trim_start_matches("node:");
        let declared = NODE.contains(&bare)
            || upward(folder).any(|up| {
                self.repo.packages.get(up).is_some_and(|p| {
                    p.names(package)
                        || p.names(&format!(
                            "@types/{}",
                            package.trim_start_matches('@').replace('/', "__")
                        ))
                })
            });
        if declared {
            Target::Nothing
        } else if matched {
            Target::NotHeld
        } else {
            Target::Undeclared(package.to_owned())
        }
    }
}

mod package;

#[cfg(test)]
mod tests;
