//! The steps of the resolution that read a `package.json` (19c, steps 4
//! and 6): a key of `imports`, and a package of the repository with its
//! `exports`, its fields and its `outDir`.

use super::{Resolver, Target, file_of, kind_of};
use crate::paths::{at_or_below, in_folder, is_source, join, upward};

impl Resolver<'_, '_, '_> {
    /// Step 4: a key of `imports` of the nearest `package.json`. In a
    /// Nuxt app (`framework`), a name that `imports` does not hold is a
    /// module of the framework (D381).
    pub(super) fn hash(&self, folder: &str, name: &str, framework: bool) -> Target {
        let not_held = if framework {
            Target::Nothing
        } else {
            Target::NotHeld
        };
        let Some((base, package)) =
            upward(folder).find_map(|up| self.repo.packages.get(up).map(|p| (up, p)))
        else {
            return not_held;
        };
        let Some(targets) = package.imports.as_ref().and_then(|map| map.find(name)) else {
            return not_held;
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
    pub(super) fn in_app(&mut self, app: usize, rest: &str, own: Option<usize>) -> Target {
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

    /// The file of a path when it is not a code or component file that is
    /// left out.
    pub(super) fn usable(&self, path: &str) -> Option<String> {
        file_of(self.repo, path).filter(|found| !(is_source(found) && (self.left)(found)))
    }
}
