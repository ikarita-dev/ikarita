//! The files on the disk that git ignores, for the note of `map` and `open`
//! (39d).

use std::path::Path;

use super::history::{NO_GLOBAL_MAGIC, variables};
use super::{Git, GitError, export, succeeded};

impl Git {
    /// The files that git ignores and does not track and that one of the
    /// patterns names (`**/db/schema.rb`), from the root, sorted:
    /// `git ls-files -z --others --ignored --exclude-standard --directory`.
    /// A folder that git ignores completely gives nothing: git does not look
    /// in it, so the call stays fast. A path that is not valid UTF-8 is left
    /// out.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn ignored_files(&self, root: &Path, patterns: &[&str]) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git ls-files";
        let patterns: Vec<String> = patterns
            .iter()
            .map(|own| format!(":(top,glob){own}"))
            .collect();
        let options = [
            "ls-files",
            "-z",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "--",
        ];
        let args: Vec<&str> = options
            .into_iter()
            .chain(patterns.iter().map(String::as_str))
            .collect();
        let more = variables(&NO_GLOBAL_MAGIC);
        let finished = succeeded(self.call_with(root, &args, COMMAND, &more, None)?, COMMAND)?;
        let mut found: Vec<String> = finished
            .stdout
            .split(|byte| *byte == 0)
            .filter(|path| !path.ends_with(b"/") && export::is_inside(path))
            .filter_map(|path| String::from_utf8(path.to_vec()).ok())
            .collect();
        found.sort();
        found.dedup();
        Ok(found)
    }
}
