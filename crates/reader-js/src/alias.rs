//! The fixed aliases of frameworks (25a, "The aliases of frameworks";
//! D381). Some frameworks give an alias in a file that git ignores
//! (`.nuxt/tsconfig.json`, `.svelte-kit/tsconfig.json`) or in code. The
//! reader applies the default of the framework only after `paths` of
//! `tsconfig.json` and `jsconfig.json` gave no match. A changed default
//! (`srcDir`, `kit.files.lib`, an alias in `vite.config.ts`) is not read.

use crate::apps::App;
use crate::paths::{in_folder, join};
use crate::scan::Repo;
use crate::word::framework_word;

/// What an alias gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Alias {
    /// A path from the root: the file of the path finds the file.
    Path(String),
    /// The path leaves the repository.
    Leaves,
    /// A module of the framework: no relation and no entry.
    Framework,
}

/// The aliases of one App.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Aliases {
    /// A Nuxt app: its source folder and its App folder.
    nuxt: Option<(String, String)>,
    /// A SvelteKit app: its App folder.
    kit: Option<String>,
    /// The folder of `@/` of Vue CLI or of the Laravel plugin of Vite.
    at: Option<String>,
}

impl Aliases {
    /// The aliases of an App, from its word and its `package.json`.
    pub(crate) fn of(repo: &Repo<'_>, app: &App) -> Self {
        let folder = app.folder.as_str();
        let package = repo.packages.get(folder);
        let names = |name: &str| package.is_some_and(|p| p.names(name));
        let word = framework_word(repo, folder, package);
        let at = if names("@vue/cli-service") {
            Some(in_folder(folder, "src"))
        } else if names("laravel-vite-plugin") {
            Some(in_folder(folder, "resources/js"))
        } else {
            None
        };
        Aliases {
            nuxt: (word == Some("Nuxt app"))
                .then(|| (crate::nuxt::source_folder(repo, folder), folder.to_owned())),
            kit: (word == Some("SvelteKit app")).then(|| folder.to_owned()),
            at,
        }
    }

    /// True for a Nuxt app: a `#` name that `imports` does not hold is a
    /// module of the framework (`#imports`, `#app`, `#components`).
    pub(crate) fn hash_is_framework(&self) -> bool {
        self.nuxt.is_some()
    }

    /// The alias of a module name, or `None`.
    pub(crate) fn find(&self, name: &str) -> Option<Alias> {
        let path = |base: &str, rest: &str| join(base, rest).map_or(Alias::Leaves, Alias::Path);
        if let Some((source, app)) = &self.nuxt {
            for (prefix, base) in [("~~/", app), ("@@/", app), ("~/", source), ("@/", source)] {
                if let Some(rest) = name.strip_prefix(prefix) {
                    return Some(path(base, rest));
                }
            }
        }
        if let Some(folder) = &self.kit {
            let lib = in_folder(folder, "src/lib");
            if name == "$lib" {
                return Some(Alias::Path(lib));
            }
            if let Some(rest) = name.strip_prefix("$lib/") {
                return Some(path(&lib, rest));
            }
            if name.starts_with("$app/") || name.starts_with("$env/") || name == "$service-worker" {
                return Some(Alias::Framework);
            }
        }
        let rest = name.strip_prefix("@/")?;
        self.at.as_deref().map(|base| path(base, rest))
    }
}

#[cfg(test)]
mod tests;
