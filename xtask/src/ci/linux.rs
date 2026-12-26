//! Clippy for Linux on a Mac (16b): the job `lint` runs on Linux, and code
//! that only a test for macOS uses is dead code there.

use std::path::Path;
use std::process::{Command, Stdio};

const TARGET: &str = "x86_64-unknown-linux-musl";

/// What the step needs; `ci` installs nothing.
const TOOLS: [&str; 2] = ["zig", "cargo-zigbuild"];

/// The arguments of `cargo-zigbuild`, from those of the step `clippy`.
pub(super) fn args(clippy: &[String]) -> Vec<String> {
    let mut args = clippy.to_vec();
    let end = args.iter().position(|arg| arg == "--");
    let at = end.unwrap_or(args.len());
    args.splice(at..at, ["--target", TARGET].map(str::to_owned));
    args
}

/// The line that says why the step does not run, or nothing.
pub(super) fn skipped(is_there: impl Fn(&str) -> bool) -> Option<String> {
    let needed = std::iter::once(TARGET).chain(TOOLS);
    let missing: Vec<&str> = needed.filter(|name| !is_there(name)).collect();
    (!missing.is_empty()).then(|| {
        format!(
            "xtask ci: SKIPPED clippy for Linux, only the CI finds its errors; not on this computer: {}",
            missing.join(", ")
        )
    })
}

/// True when the target or the tool is on this computer.
pub(super) fn is_there(name: &str) -> bool {
    if name != TARGET {
        let version = if name == "zig" {
            "version"
        } else {
            "--version"
        };
        let mut tool = Command::new(name);
        tool.arg(version)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        return tool.status().is_ok_and(|status| status.success());
    }
    let mut rustc = Command::new("rustc");
    let folder = rustc.args(["--print", "target-libdir", "--target", TARGET]);
    folder.output().is_ok_and(|out| {
        let path = String::from_utf8_lossy(&out.stdout);
        out.status.success() && Path::new(path.trim()).is_dir()
    })
}
