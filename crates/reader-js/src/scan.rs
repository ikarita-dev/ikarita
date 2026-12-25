//! What the reader takes from the list of files before a parse (19a): the
//! files and folders of the tree, each `package.json`, the folders of a
//! crate or a Go module, the Wrangler files and the scripts that each HTML
//! file loads.

use std::collections::{BTreeMap, HashSet};

use ikarita_model::ReaderError;

use crate::html::scripts;
use crate::manifest::{LIMIT, Package};
use crate::paths::{file_name, folder_of, is_html, is_skipped, upward};
use crate::workers::{Worker, chosen, worker};

/// The bytes of a file of the tree, at most one byte over `LIMIT`.
pub(crate) type Bytes<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, ReaderError>;

/// The files of the tree, and the configuration that the reader reads.
pub(crate) struct Repo<'a> {
    pub files: &'a [String],
    pub set: HashSet<&'a str>,
    /// Each folder that holds a file, at any depth, with `.`.
    pub folders: HashSet<&'a str>,
    /// Each `package.json` that is not in a skipped path, by its folder.
    pub packages: BTreeMap<&'a str, Package>,
    /// The folders of a `Cargo.toml` or a `go.mod`.
    pub manifests: HashSet<&'a str>,
    pub workers: Vec<Worker>,
    /// The `src` of each `<script>` of each HTML file, by its path.
    pub scripts: BTreeMap<&'a str, Vec<String>>,
    /// The HTML files whose text is a page and not a template (19a,
    /// "Step 3", rule 3).
    pub pages: HashSet<&'a str>,
    /// The providers of each Prisma schema, by its path (21a).
    pub prisma: BTreeMap<&'a str, Vec<String>>,
    /// The models of each Prisma schema with their tables, by its path.
    pub models: BTreeMap<&'a str, Vec<crate::prisma::Model>>,
    /// The crons of each `vercel.json`, by its path; `None` for a file
    /// that cannot be read (21c).
    pub vercel: BTreeMap<&'a str, Option<Vec<crate::vercel::Cron>>>,
    /// The pins of each `config/importmap.rb`, by the folder of its Rails
    /// app (27e, D420).
    pub importmaps: BTreeMap<String, crate::importmap::Importmap>,
}

impl<'a> Repo<'a> {
    /// Reads the configuration of the list.
    ///
    /// # Errors
    ///
    /// `ReadFailed` when a file of the list cannot be read.
    pub(crate) fn new(files: &'a [String], bytes: Bytes<'_>) -> Result<Self, ReaderError> {
        let mut repo = Repo {
            files,
            set: files.iter().map(String::as_str).collect(),
            folders: HashSet::new(),
            packages: BTreeMap::new(),
            manifests: HashSet::new(),
            workers: Vec::new(),
            scripts: BTreeMap::new(),
            pages: HashSet::new(),
            prisma: BTreeMap::new(),
            models: BTreeMap::new(),
            vercel: BTreeMap::new(),
            importmaps: BTreeMap::new(),
        };
        for path in files {
            for folder in upward(folder_of(path)) {
                if !repo.folders.insert(folder) {
                    break;
                }
            }
            if is_skipped(path) {
                continue;
            }
            match file_name(path) {
                "package.json" => {
                    let package = Package::read(path, &bytes(path)?);
                    repo.packages.insert(folder_of(path), package);
                }
                "vercel.json" => {
                    repo.vercel
                        .insert(path, crate::vercel::crons(&bytes(path)?));
                }
                "importmap.rb"
                    if path == "config/importmap.rb" || path.ends_with("/config/importmap.rb") =>
                {
                    let bytes = bytes(path)?;
                    if bytes.len() <= LIMIT {
                        let rails = folder_of(folder_of(path));
                        let text = String::from_utf8_lossy(&bytes);
                        repo.importmaps
                            .insert(rails.to_owned(), crate::importmap::read(&text));
                    }
                }
                "importmap.php" => {
                    let bytes = bytes(path)?;
                    if bytes.len() <= LIMIT {
                        let text = String::from_utf8_lossy(&bytes);
                        repo.importmaps.insert(
                            folder_of(path).to_owned(),
                            crate::importmap::read_php(&text),
                        );
                    }
                }
                "Cargo.toml" | "go.mod" => {
                    repo.manifests.insert(folder_of(path));
                }
                name if name.ends_with(".prisma") => {
                    let bytes = bytes(path)?;
                    if bytes.len() <= LIMIT {
                        let text = String::from_utf8_lossy(&bytes);
                        repo.prisma.insert(path, crate::prisma::providers(&text));
                        repo.models.insert(path, crate::prisma::models(&text));
                    }
                }
                _ if is_html(path) => {
                    let bytes = bytes(path)?;
                    if bytes.len() <= LIMIT {
                        let text = String::from_utf8_lossy(&bytes);
                        repo.scripts.insert(path, scripts(&text));
                        if crate::html::is_page(&text) {
                            repo.pages.insert(path);
                        }
                    }
                }
                _ => {}
            }
        }
        for path in chosen(files) {
            repo.workers.push(worker(path, &bytes(path)?));
        }
        Ok(repo)
    }

    /// True when the folder holds a file at any depth: it is in the tree.
    pub(crate) fn has_folder(&self, folder: &str) -> bool {
        self.folders.contains(folder)
    }

    /// True when the list has the path.
    pub(crate) fn has(&self, path: &str) -> bool {
        self.set.contains(path)
    }
}

#[cfg(test)]
mod tests;
