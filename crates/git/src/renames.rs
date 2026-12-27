//! The renames between `HEAD` and the index or the working folder (29a, "Moves and removals"): the entry of a description file follows its part.

use std::path::Path;

use super::changes::Side;
use super::programs::Programs;
use super::{Git, GitError, succeeded};

/// The changes from `HEAD` that a part or its description follows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Renames {
    /// From the old path to the new path.
    pub renames: Vec<(String, String)>,
    /// The path of now of each file that is new or has another content.
    pub changed: Vec<String>,
}

impl Git {
    /// The changes from `HEAD` to the side: `git diff --name-status -M -z [--cached] HEAD`. For
    /// the working folder, `new` are the paths that `HEAD` can lack: a
    /// temporary index of `HEAD` with these paths (`git add
    /// --intent-to-add`) shows them to git, so a rename that is not staged
    /// counts too, and the index of the person does not change.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails, `Write` for the temporary folder.
    pub fn renames(&self, top: &Path, side: Side, new: &[String]) -> Result<Renames, GitError> {
        let folder = self.temp_folder(top)?;
        let index = folder.path().join("index");
        let mut args = vec!["-c", "diff.autoRefreshIndex=true"];
        args.extend(["diff", "--name-status", "-M", "-z", "--no-relative"]);
        args.extend(["--no-ext-diff", "--no-textconv", "--ignore-submodules"]);
        let more = match side {
            Side::Index => {
                args.push("--cached");
                Vec::new()
            }
            Side::Working => {
                let more = Self::index_var(Some(&index));
                self.head_index(top, &index)?;
                let known = self.index_paths(top, Some(&index), ".")?;
                let new: Vec<String> = new
                    .iter()
                    .filter(|path| known.binary_search(path).is_err())
                    .cloned()
                    .collect();
                let add = ["add", "--intent-to-add", "-f"];
                self.add_with(Programs::NoFilter, top, Some(&index), &new, &add)?;
                more
            }
        };
        args.extend(["HEAD", "--"]);
        const COMMAND: &str = "git diff";
        let finished = self.call_as(Programs::NoFilter, top, &args, COMMAND, &more, None)?;
        let finished = succeeded(finished, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let mut words = text.split('\0');
        let mut found = Renames::default();
        while let Some(status) = words.next().filter(|status| !status.is_empty()) {
            let old = words.next().unwrap_or_default();
            if status.starts_with(['R', 'C']) {
                let new = words.next().unwrap_or_default();
                found.changed.push(new.to_owned());
                if status.starts_with('R') {
                    found.renames.push((old.to_owned(), new.to_owned()));
                }
            } else if !status.starts_with('D') {
                found.changed.push(old.to_owned());
            }
        }
        if side == Side::Working {
            let same = self.drop_same(top, "HEAD", &found.changed)?;
            found.changed.retain(|path| !same.contains(path));
        }
        Ok(found)
    }
}
