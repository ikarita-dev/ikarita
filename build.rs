//! Marks a release build (11c, "The builds", D161): the cfg
//! `release_build` is set for a build of the published package (cargo
//! writes `Cargo.toml.orig` into each package, and git never tracks it),
//! and for a build of the release workflow, which sets the variable
//! `<NAME>_RELEASE_VERSION` to the version of the package. Each other
//! build (a clone, `cargo install --path`, `cargo install --git`) is a
//! build from source.

use std::env;
use std::path::Path;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(release_build)");
    println!("cargo::rerun-if-changed=build.rs");
    let name = env::var("CARGO_PKG_NAME").unwrap_or_default();
    let variable = format!("{}_RELEASE_VERSION", name.to_ascii_uppercase());
    println!("cargo::rerun-if-env-changed={variable}");
    let folder = env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default();
    let packaged = Path::new(&folder).join("Cargo.toml.orig").is_file();
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let workflow = env::var(&variable).is_ok_and(|value| !version.is_empty() && value == version);
    if packaged || workflow {
        println!("cargo::rustc-cfg=release_build");
    }
}
