//! How a module name finds a file (19c, "How a module name finds a
//! file"; D224): the first step that applies decides. The reader never
//! guesses: a name gives one file, an App, or an honest entry.

use std::collections::HashMap;

use crate::apps::{Apps, Owner, Source};
use crate::paths::{at_or_below, folder_of, in_folder, is_code, is_component, join, upward};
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
    /// A component file: the repository entry says it.
    Component,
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
    tries.into_iter().find(|path| repo.has(path))
}

/// What a found file gives.
fn kind_of(path: String) -> Target {
    if is_code(&path) {
        Target::File(path)
    } else if is_component(&path) {
        Target::Component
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
        Resolver {
            repo,
            apps,
            configs,
            left,
            names,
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
            return self.hash(folder, name);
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

    /// Step 4: a key of `imports` of the nearest `package.json`.
    fn hash(&self, folder: &str, name: &str) -> Target {
        let Some((base, package)) =
            upward(folder).find_map(|up| self.repo.packages.get(up).map(|p| (up, p)))
        else {
            return Target::NotHeld;
        };
        let Some(targets) = package.imports.as_ref().and_then(|map| map.find(name)) else {
            return Target::NotHeld;
        };
        for target in targets {
            if !target.starts_with("./") {
                return Target::Nothing;
            }
            if let Some(found) = join(base, &target).and_then(|p| file_of(self.repo, &p)) {
                return kind_of(found);
            }
        }
        Target::NotHeld
    }

    /// Step 6: a package of the repository (19c, "A package of the
    /// repository").
    fn in_app(&mut self, app: usize, rest: &str, own: Option<usize>) -> Target {
        let folder = self.apps.list[app].folder.clone();
        let Some(package) = self.repo.packages.get(folder.as_str()) else {
            return Target::App(app);
        };
        let targets: Vec<String> = match &package.exports {
            Some(exports) => {
                let key = if rest.is_empty() {
                    ".".to_owned()
                } else {
                    format!("./{rest}")
                };
                exports.find(&key).unwrap_or_default()
            }
            None if rest.is_empty() => {
                let fields: Vec<String> = ["source", "types", "module", "main"]
                    .iter()
                    .filter_map(|key| package.field(key).map(str::to_owned))
                    .collect();
                if fields.is_empty() {
                    vec![".".to_owned()]
                } else {
                    fields
                }
            }
            None => vec![rest.to_owned()],
        };
        if let Some(found) = self.package_file(&folder, &targets) {
            return kind_of(found);
        }
        if own == Some(app) {
            Target::Nothing
        } else {
            Target::App(app)
        }
    }

    /// The first file that the targets of a package find, as an import of
    /// the package finds it: the target, then the target with `outDir` of
    /// the package replaced by `rootDir` (19c, steps 2 and 3).
    pub(crate) fn package_file(&mut self, folder: &str, targets: &[String]) -> Option<String> {
        let paths: Vec<String> = targets.iter().filter_map(|t| join(folder, t)).collect();
        if let Some(found) = paths.iter().find_map(|path| self.usable(path)) {
            return Some(found);
        }
        let config = self.configs.own(folder)?;
        let out = config.out_dir.as_ref()?;
        let root = config.root_dir.clone().unwrap_or_else(|| {
            let src = in_folder(folder, "src");
            if self.repo.has_folder(&src) {
                src
            } else {
                folder.to_owned()
            }
        });
        paths.iter().find_map(|path| {
            let path = path
                .strip_suffix(".d.ts")
                .map_or_else(|| path.clone(), |stem| format!("{stem}.js"));
            if path == *out || !at_or_below(out, &path) {
                return None;
            }
            let tail = if out == "." {
                path.as_str()
            } else {
                &path[out.len() + 1..]
            };
            self.usable(&in_folder(&root, tail))
        })
    }

    /// The file of a path when it is not a code file that is left out.
    fn usable(&self, path: &str) -> Option<String> {
        file_of(self.repo, path).filter(|found| !(is_code(found) && (self.left)(found)))
    }
}

#[cfg(test)]
mod tests;
