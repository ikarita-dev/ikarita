//! The prepared files of the share service in its local Workers runtime
//! (16b, "The share service"): the built Worker, the assets and the
//! configuration of the tests, made one time for each run of the tests.
//!
//! The Worker is built one time with `worker-build --release`. The assets
//! are made by `cargo xtask view <version> --out <folder>` in a temporary
//! folder, with a copy of the view under a second version, so that no
//! test writes into the repository. The configuration is the
//! `wrangler.toml` of the service with three changes for the tests: `main`
//! names the built Worker, the assets are the temporary folder, and there
//! is no build command, so that two services can start at the same time.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The version of this build: the view in `v/<VERSION>/`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A second version with a view: a copy of the view of this build (14b,
/// "Tests", 5: a share of each version in `assets/v/` opens).
pub const OTHER_VERSION: &str = "0.0.0-test";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn service_folder() -> PathBuf {
    root().join("share-service")
}

/// Runs a program to its end, or fails the test with its output.
fn run(program: &str, args: &[&str], folder: &Path) {
    let output = Command::new(program)
        .args(args)
        .current_dir(folder)
        .output()
        .unwrap_or_else(|error| panic!("{program} cannot start: {error}"));
    assert!(
        output.status.success(),
        "{program} {args:?} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The prepared files: the built Worker, the assets and the configuration
/// of the tests.
pub struct Prepared {
    pub config: PathBuf,
    pub assets: PathBuf,
}

pub fn prepared() -> &'static Prepared {
    static PREPARED: OnceLock<Prepared> = OnceLock::new();
    PREPARED.get_or_init(|| {
        let wrangler = service_folder().join("node_modules/.bin/wrangler");
        assert!(
            wrangler.exists(),
            "no wrangler at {}: run \"npm ci\" in share-service/",
            wrangler.display()
        );
        run("worker-build", &["--release"], &service_folder());
        // In the target folder: a new run writes the same folder again.
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("share-tests");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let folder = folder.canonicalize().expect("a real folder");
        let assets = folder.join("assets");
        let out = assets.to_string_lossy().into_owned();
        run(
            "cargo",
            &[
                "run",
                "--locked",
                "-q",
                "--package",
                "xtask",
                "--",
                "view",
                VERSION,
                "--out",
                &out,
            ],
            &root(),
        );
        let other = assets.join("v").join(OTHER_VERSION);
        fs::create_dir_all(&other).expect("a folder");
        for entry in fs::read_dir(assets.join("v").join(VERSION)).expect("the view") {
            let entry = entry.expect("a file");
            fs::copy(entry.path(), other.join(entry.file_name())).expect("a copy");
        }
        let config = folder.join("wrangler.toml");
        fs::write(&config, test_config(&assets)).expect("the configuration");
        Prepared { config, assets }
    })
}

/// The configuration of a service whose assets have no view of this
/// version: `share` of this build gets `422` (14c, "Tests", 3).
pub fn without_view() -> &'static Path {
    static CONFIG: OnceLock<PathBuf> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let assets = &prepared().assets;
        let folder = assets.parent().expect("a folder").join("without-view");
        let _ = fs::remove_dir_all(&folder);
        copy_folder(assets, &folder.join("assets"));
        fs::remove_dir_all(folder.join("assets/v").join(VERSION)).expect("the view");
        let config = folder.join("wrangler.toml");
        fs::write(&config, test_config(&folder.join("assets"))).expect("the configuration");
        config
    })
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("a folder");
    for entry in fs::read_dir(from).expect("a folder") {
        let entry = entry.expect("an entry");
        if entry.file_type().expect("a type").is_dir() {
            copy_folder(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).expect("a copy");
        }
    }
}

/// The `wrangler.toml` of the service for the tests.
fn test_config(assets: &Path) -> String {
    let real = fs::read_to_string(service_folder().join("wrangler.toml")).expect("wrangler.toml");
    let main = service_folder().join("build/worker/shim.mjs");
    let mut lines = Vec::new();
    let mut in_build = false;
    for line in real.lines() {
        if line.starts_with('[') {
            in_build = line == "[build]";
        }
        if in_build {
            continue;
        }
        if line.starts_with("main = ") {
            lines.push(format!("main = {:?}", main.to_string_lossy()));
        } else if line.starts_with("directory = ") {
            lines.push(format!("directory = {:?}", assets.to_string_lossy()));
        } else {
            lines.push(line.to_owned());
        }
    }
    assert!(!lines.iter().any(|line| line.starts_with("command = ")));
    format!("{}\n", lines.join("\n"))
}
