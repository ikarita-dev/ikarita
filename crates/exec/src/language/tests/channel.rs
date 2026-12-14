//! The channel of a toolchain file of the repository (03e): `cargo` runs
//! with it, and a channel that is not installed gives an error that names
//! it.

use ikarita_model::{Program, RunError};

use super::{CARGO, Setup, run};
use crate::channel::is_channel;
use crate::language::{LanguageRunner, missing_toolchain};
use crate::support::TempDir;

#[test]
fn cargo_runs_with_the_channel_of_the_toolchain_file() {
    let setup = Setup::new();
    setup.program(
        "cargo",
        "echo \"[$RUSTUP_TOOLCHAIN] [$RUSTUP_AUTO_INSTALL]\"",
    );
    let root = setup.tree.path();
    std::fs::create_dir(root.join("app")).expect("a folder");
    std::fs::write(root.join("app/Cargo.toml"), "").expect("a file");
    let runner = setup.runner();
    for (text, expected) in [
        (
            "[toolchain]\nchannel = \"nightly-2026-01-02\"\n",
            "[nightly-2026-01-02] [0]",
        ),
        ("[toolchain]\npath = \"/opt/tc\"\n", "[] [0]"),
        ("[toolchain]\nchannel = \"nightly; touch x\"\n", "[] [0]"),
    ] {
        std::fs::write(root.join("rust-toolchain.toml"), text).expect("a file");
        let output = run(&runner, Program::Cargo, CARGO, "app").expect("an output");
        let shown = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        // With no channel, the variable of the person stays: `cargo test`
        // sets one.
        let person = std::env::var("RUSTUP_TOOLCHAIN").unwrap_or_default();
        let expected = expected.replace("[] ", &format!("[{person}] "));
        assert_eq!(shown, expected, "{text}");
    }
}

/// A crate with this toolchain file, run with the real `cargo`.
fn real_cargo(file: &str, text: &str) -> Result<ikarita_model::RunOutput, RunError> {
    let tree = TempDir::new();
    let root = tree.path();
    std::fs::create_dir(root.join("src")).expect("a folder");
    std::fs::write(root.join("src/lib.rs"), "").expect("a file");
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("a manifest");
    std::fs::write(root.join(file), text).expect("a toolchain file");
    let runner = LanguageRunner::new(root)
        .expect("a runner")
        .with_files(&[file.to_owned()]);
    run(&runner, Program::Cargo, CARGO, ".")
}

/// The name of the active toolchain of this repository, as rustup gives
/// it (for example `stable-aarch64-apple-darwin`), and the same name
/// without the host (`stable`): both are installed. The version of
/// `rustc --version` is not: rustup installs the toolchain file of the
/// repository (`channel = "stable"`) as `stable-<host>`, so a toolchain
/// with the name of the version is often absent.
fn installed_channels() -> Vec<String> {
    let output = std::process::Command::new("rustup")
        .args(["show", "active-toolchain"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("RUSTUP_AUTO_INSTALL", "0")
        .output()
        .expect("rustup runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let name = text
        .split_whitespace()
        .next()
        .expect("an active toolchain")
        .to_owned();
    let host = std::process::Command::new("rustc")
        .arg("-vV")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .output()
        .expect("rustc runs");
    let host = String::from_utf8_lossy(&host.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .expect("a host");
    let mut channels = vec![name.clone()];
    if let Some(short) = name.strip_suffix(&format!("-{host}")) {
        channels.push(short.to_owned());
    }
    for channel in &channels {
        assert!(is_channel(channel), "{channel}");
    }
    channels
}

#[test]
fn the_real_cargo_runs_with_an_installed_channel() {
    for channel in installed_channels() {
        for (file, text) in [
            (
                "rust-toolchain.toml",
                format!("[toolchain]\nchannel = \"{channel}\"\n"),
            ),
            ("rust-toolchain", format!("{channel}\n")),
        ] {
            let output = real_cargo(file, &text).expect("cargo runs");
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            assert!(output.success, "{channel} {file}: {stderr}");
        }
    }
}

#[test]
fn a_channel_that_is_not_installed_is_named() {
    let text = "[toolchain]\nchannel = \"nightly-2001-01-01\"\n";
    let error = real_cargo("rust-toolchain.toml", text).expect_err("an error");
    let RunError::CommandFailed {
        command, message, ..
    } = error
    else {
        panic!("{error:?}");
    };
    assert_eq!(command, "cargo metadata");
    assert_eq!(
        message,
        "needs the Rust toolchain nightly-2001-01-01, which is not installed"
    );
    assert_eq!(missing_toolchain(&message), Some("nightly-2001-01-01"));
}
