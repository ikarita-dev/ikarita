//! The workspaces of the tree (04a, steps 4 and 5 of "How the reader
//! finds its files", "The call of cargo", "When cargo metadata fails"):
//! one call of `cargo metadata` for each candidate that no earlier result
//! covers.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use ikarita_model::{
    CommandRunner, Folder, NotLookedFor, Place, Program, ReaderError, RunOutput, Tree,
};
use serde::Deserialize;

use crate::manifest::has_workspace_table;
use crate::merge::folder_of;
use crate::resolve::parent;

/// The entry for a package that its workspace does not include (04a).
pub(crate) const NOT_INCLUDED: &str = "Cargo packages under a workspace that does not include them";

/// The message of a workspace outside the tree (04a, 10d).
pub(crate) const OUTSIDE: &str = "belongs to a Cargo workspace outside the repository";

/// The fields of the result of `cargo metadata` that the reader uses.
#[derive(Debug, Deserialize)]
pub(crate) struct Metadata {
    pub workspace_root: PathBuf,
    pub packages: Vec<Package>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Package {
    pub name: String,
    pub manifest_path: PathBuf,
    pub description: Option<String>,
    pub targets: Vec<Target>,
    pub dependencies: Vec<Dependency>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Target {
    pub kind: Vec<String>,
    pub crate_types: Vec<String>,
    pub name: String,
    pub src_path: PathBuf,
    /// The edition of the target, for the resolution of paths (04c).
    #[serde(default)]
    pub edition: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Dependency {
    pub name: String,
    pub kind: Option<String>,
    /// The key in `Cargo.toml` when it is not the package name.
    #[serde(default)]
    pub rename: Option<String>,
    /// The folder of a path dependency.
    #[serde(default)]
    pub path: Option<PathBuf>,
    /// The version requirement; `*` when the manifest gives none.
    #[serde(default)]
    pub req: String,
    /// The features that the manifest writes.
    #[serde(default)]
    pub features: Vec<String>,
}

/// One kept workspace: its root folder, relative to the root of the tree,
/// and its packages.
#[derive(Debug)]
pub(crate) struct Workspace {
    pub root: String,
    pub packages: Vec<Package>,
    /// True when its root `Cargo.toml` has a table `[workspace]`.
    pub table: bool,
}

/// The paths of the tree: a path from `cargo` becomes relative to the
/// root, after the symbolic links of both are resolved (04a). When the
/// path, as `cargo` spells it, is a file or a folder of the file list
/// with no symbolic link on the way, it keeps that spelling: on macOS the
/// resolved path has the spelling of the disk (a decomposed `é`), and git
/// lists the precomposed one.
pub(crate) struct Paths {
    given: PathBuf,
    resolved: PathBuf,
    /// The files of the list and their folders, as the list spells them.
    listed: BTreeSet<String>,
}

impl Paths {
    pub(crate) fn new(root: &Path) -> Self {
        Paths {
            given: root.to_path_buf(),
            resolved: root.canonicalize().unwrap_or_else(|_| root.to_path_buf()),
            listed: BTreeSet::new(),
        }
    }

    /// The same paths, with the spelling of the files of the list.
    pub(crate) fn listing(mut self, files: &BTreeSet<String>) -> Self {
        for file in files {
            self.listed.insert(file.clone());
            let mut at = file.as_str();
            while let Some((folder, _)) = at.rsplit_once('/') {
                if !self.listed.insert(folder.to_owned()) {
                    break;
                }
                at = folder;
            }
        }
        self
    }

    /// The path relative to the root, with `/`, the empty text for the
    /// root itself, or `None` for a path outside the tree.
    pub(crate) fn relative(&self, path: &Path) -> Option<String> {
        if let Some(spelled) = self.as_listed(path) {
            return Some(spelled);
        }
        let resolved = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let rest = resolved.strip_prefix(&self.resolved).ok()?;
        let names: Option<Vec<&str>> = rest.iter().map(|name| name.to_str()).collect();
        Some(names?.join("/"))
    }

    /// The path below the root as it is spelled, when that is a file or
    /// a folder of the list and no name on the way is a symbolic link.
    fn as_listed(&self, path: &Path) -> Option<String> {
        let (root, rest) = [&self.given, &self.resolved]
            .into_iter()
            .find_map(|root| Some((root, path.strip_prefix(root).ok()?)))?;
        let mut names = Vec::new();
        let mut at = root.clone();
        for component in rest.components() {
            let Component::Normal(name) = component else {
                return None;
            };
            names.push(name.to_str()?);
            at.push(name);
            if std::fs::symlink_metadata(&at)
                .ok()?
                .file_type()
                .is_symlink()
            {
                return None;
            }
        }
        let relative = names.join("/");
        self.listed.contains(&relative).then_some(relative)
    }
}

/// The kept workspaces, in the order of the candidates, and the entries
/// of the packages that their workspace does not include.
///
/// # Errors
///
/// `MissingCommand`, `BrokenManifest` or `CommandFailed` (04a).
pub(crate) fn workspaces(
    tree: &Tree,
    run: &dyn CommandRunner,
    paths: &Paths,
    candidates: &[String],
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<(Vec<Workspace>, Vec<NotLookedFor>), ReaderError> {
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut kept: Vec<Workspace> = Vec::new();
    let mut entries = Vec::new();
    for candidate in candidates {
        if covered.contains(candidate) {
            continue;
        }
        let metadata = match metadata(run, candidate)? {
            Called::Result(mut metadata) => {
                let same = spelling::identity;
                spelling::respell(&mut metadata, &tree.root, paths, candidates, &same);
                if !spelling::holds(&metadata, paths, candidate) {
                    entries.push(NotLookedFor {
                        text: spelling::OTHER_PATH.to_owned(),
                        place: Some(Place::file(candidate)),
                    });
                    continue;
                }
                metadata
            }
            Called::Refused(message) if outside_its_workspace(&message, &kept, candidate) => {
                entries.push(NotLookedFor {
                    text: NOT_INCLUDED.to_owned(),
                    place: Some(Place::file(candidate)),
                });
                continue;
            }
            Called::Refused(message) => {
                return Err(ReaderError::BrokenManifest {
                    path: candidate.clone(),
                    line: None,
                    message,
                });
            }
        };
        let Some(root) = paths.relative(&metadata.workspace_root) else {
            return Err(ReaderError::BrokenManifest {
                path: candidate.clone(),
                line: None,
                message: OUTSIDE.to_owned(),
            });
        };
        covered.insert(join(&root, "Cargo.toml"));
        for package in &metadata.packages {
            if let Some(manifest) = paths.relative(&package.manifest_path) {
                covered.insert(manifest);
            }
        }
        if !kept.iter().any(|workspace| workspace.root == root) {
            let manifest = join(&root, "Cargo.toml");
            let table = read(&manifest).is_some_and(|text| has_workspace_table(&text));
            kept.push(Workspace {
                root,
                packages: metadata.packages,
                table,
            });
        }
    }
    Ok((kept, entries))
}

/// The end of one call of `cargo metadata`.
enum Called {
    Result(Metadata),
    /// `cargo` stopped with a code that is not 0, with its standard error.
    Refused(String),
}

fn metadata(run: &dyn CommandRunner, candidate: &str) -> Result<Called, ReaderError> {
    let folder = folder_of(&parent(candidate)).map_err(|error| ReaderError::Internal {
        message: error.to_string(),
    })?;
    let output = call(run, candidate, &folder)?;
    if !output.success {
        return Ok(Called::Refused(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map(Called::Result)
        .map_err(|error| ReaderError::CommandFailed {
            command: "cargo metadata".to_owned(),
            folder,
            // 10d: the first line is the fixed text; the reason of the
            // parser is a detail line.
            message: format!("its output is not valid JSON\n{error}"),
        })
}

/// The call for the candidate, in its folder, with the manifest relative
/// to that folder: the runner makes it absolute without passing the root
/// through a text, so a root that is not UTF-8 is not changed (03e).
fn call(
    run: &dyn CommandRunner,
    candidate: &str,
    folder: &Folder,
) -> Result<RunOutput, ReaderError> {
    let args = [
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--offline",
        "--manifest-path",
        "Cargo.toml",
    ];
    run.run(Program::Cargo, &args, folder)
        .map_err(|error| ReaderError::from_run(error, candidate))
}

/// The first line of the error of `cargo` for a package under a
/// workspace that does not include it, then the lines that name the
/// package and the workspace (measured with cargo 1.100.1; the text has
/// not changed since cargo 1.0).
const NOT_A_MEMBER: &str = "error: current package believes it's in a workspace when it's not:";

/// True when `cargo` refused the candidate because it is a package under a
/// workspace that does not include it (04a, step 5.2): the standard error
/// of `cargo` starts with the fixed text of `cargo` for that case, which
/// names the candidate (`current:`) and the root `Cargo.toml` of a kept
/// workspace with a table `[workspace]` in a folder above it
/// (`workspace:`). The runner removed the root of the tree from the
/// paths. Each other refusal, also of a package under a workspace (a
/// syntax error, or a name that holds the words of `cargo`), is a broken
/// manifest.
fn outside_its_workspace(message: &str, kept: &[Workspace], candidate: &str) -> bool {
    kept.iter()
        .filter(|workspace| workspace.table && is_above(&workspace.root, candidate))
        .any(|workspace| {
            let manifest = join(&workspace.root, "Cargo.toml");
            message.starts_with(&format!(
                "{NOT_A_MEMBER}\ncurrent:   {candidate}\nworkspace: {manifest}\n"
            ))
        })
}

/// True when the folder is a folder above the file: the root of the tree
/// (the empty text) is above each file.
fn is_above(folder: &str, file: &str) -> bool {
    folder.is_empty() || file.starts_with(&format!("{folder}/"))
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

mod spelling;

#[cfg(test)]
mod tests;
