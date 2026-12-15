//! The task `mark`: git never tracks a file named `Cargo.toml.orig` (16a,
//! D161). Cargo writes that file only into a package, so the build
//! script of the tool takes it as the mark of a build of the published
//! package, a release build (11c, "The builds"). A tracked copy would make
//! each build of a clone a release build.

#[cfg(test)]
mod tests;

use std::path::Path;

use crate::error::Error;
use crate::files;
use crate::git::GitEnv;

/// The name of the file that marks a package.
const MARK: &[u8] = b"Cargo.toml.orig";

/// The folder of the test data: the examples copy the folders of
/// registry packages, which have the file, and cargo never builds them as
/// a package of this workspace (the workspace excludes `testdata`).
const TEST_DATA: &[u8] = b"testdata/";

/// One finding for each tracked file named `Cargo.toml.orig` outside the
/// test data.
pub fn check(root: &Path, env: &GitEnv) -> Result<Vec<String>, Error> {
    Ok(files::tracked_files(root, env)?
        .into_iter()
        .filter(|path| !path.starts_with(TEST_DATA))
        .filter(|path| path.rsplit(|byte| *byte == b'/').next() == Some(MARK))
        .map(|path| {
            format!(
                "{}: git tracks this file, so each build of this folder is a release build (11c, D161); delete it",
                String::from_utf8_lossy(&path)
            )
        })
        .collect())
}
