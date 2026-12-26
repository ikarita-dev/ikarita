//! The build with the oldest Rust (16a): the job `msrv` builds the published
//! program with the `rust-version` of the workspace. The code that a newer
//! Rust accepts can fail there.

use std::path::Path;
use std::process::Command;

use ikarita_model::NAME;

use crate::error::Error;

/// The `rust-version` of the workspace, for example `1.89`.
pub(super) fn version(root: &Path) -> Result<String, Error> {
    let path = root.join("Cargo.toml");
    let text = std::fs::read_to_string(&path).map_err(|source| Error::Read {
        path: path.clone(),
        source,
    })?;
    let found = text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "rust-version").then(|| value.trim().trim_matches('"').to_owned())
    });
    found.ok_or_else(|| Error::Program {
        program: "xtask ci".to_owned(),
        detail: format!("no rust-version in {}", path.display()),
    })
}

/// The arguments of `cargo`: those of the job `msrv`, with `check` in the
/// place of `build`, which finds the same errors of the language and of the
/// library in less time. It uses the target folder of the other steps: each
/// Rust keeps its own files there.
pub(super) fn args(version: &str) -> Vec<String> {
    let args = format!("+{version} check --locked --package {NAME}");
    args.split(' ').map(str::to_owned).collect()
}

/// The line that says why the step does not run, or nothing. `ci` installs
/// nothing, and `cargo +<version>` can install a toolchain by itself.
pub(super) fn skipped(version: &str, toolchains: &str) -> Option<String> {
    let start = format!("{version}-");
    let is_there = toolchains.lines().any(|line| line.starts_with(&start));
    (!is_there).then(|| {
        format!(
            "xtask ci: SKIPPED the check with Rust {version}, the oldest one, only the CI finds its errors; not on this computer: the toolchain {version} (rustup toolchain install {version} --profile minimal)"
        )
    })
}

/// The toolchains of this computer, one on each line; empty with no rustup.
pub(super) fn toolchains() -> String {
    let listed = Command::new("rustup").args(["toolchain", "list"]).output();
    listed.map_or_else(
        |_| String::new(),
        |out| String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}
