//! The renames between `HEAD` and the index or the working folder (29a, "Moves and removals"): the entry of a description file follows its part.

use std::path::Path;

use super::changes::Side;
use super::{Git, GitError, succeeded};

impl Git {
    /// The renames of git from `HEAD` to the side, from the old path to
    /// the new path: `git diff --name-status -M -z [--cached] HEAD`. For
    /// the working folder, `new` are the paths that `HEAD` can lack: a
    /// temporary index of `HEAD` with these paths (`git add
    /// --intent-to-add`) shows them to git, so a rename that is not staged
    /// counts too, and the index of the person does not change.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails, `Write` for the temporary folder.
    pub fn renames(
        &self,
        top: &Path,
        side: Side,
        new: &[String],
    ) -> Result<Vec<(String, String)>, GitError> {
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
                const READ: &str = "git read-tree";
                succeeded(
                    self.call_with(top, &["read-tree", "HEAD"], READ, &more, None)?,
                    READ,
                )?;
                let known = self.index_paths(top, Some(&index), ".")?;
                let new: Vec<String> = new
                    .iter()
                    .filter(|path| known.binary_search(path).is_err())
                    .cloned()
                    .collect();
                self.add_with(top, Some(&index), &new, &["add", "--intent-to-add", "-f"])?;
                more
            }
        };
        args.extend(["HEAD", "--"]);
        const COMMAND: &str = "git diff";
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let mut words = text.split('\0');
        let mut renames = Vec::new();
        while let Some(status) = words.next().filter(|status| !status.is_empty()) {
            let old = words.next().unwrap_or_default();
            if status.starts_with(['R', 'C']) {
                let new = words.next().unwrap_or_default();
                if status.starts_with('R') {
                    renames.push((old.to_owned(), new.to_owned()));
                }
            }
        }
        Ok(renames)
    }
}
