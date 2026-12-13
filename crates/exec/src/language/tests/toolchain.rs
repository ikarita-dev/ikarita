//! `cargo` runs in a folder outside the repository, with the absolute
//! path of the manifest, so that a toolchain file of the repository has
//! no effect (03e).

use ikarita_model::Program;

use super::{CARGO, Setup, run};
use crate::call::find_program;
use crate::language::LanguageRunner;
use crate::support::{TempDir, lines, write_program};

#[test]
fn cargo_runs_in_the_root_folder_of_the_system_with_the_absolute_manifest() {
    let setup = Setup::new();
    setup.program("cargo", "pwd -P; echo \"$*\"");
    std::fs::create_dir(setup.tree.path().join("app")).expect("a folder");
    std::fs::write(setup.tree.path().join("app/Cargo.toml"), "").expect("a file");
    let runner = setup.runner();
    let app = setup.tree.path().join("app");
    let manifest = app.join("Cargo.toml").display().to_string();
    let mut args = CARGO.to_vec();
    args.extend(["--manifest-path", "Cargo.toml"]);
    let output = run(&runner, Program::Cargo, &args, "app").expect("an output");
    let expected =
        format!("metadata --format-version 1 --no-deps --offline --manifest-path {manifest}");
    assert_eq!(lines(&output.stdout), ["/".to_owned(), expected]);
    // `--manifest-path=…`, and no manifest: the manifest of the folder.
    let mut args = CARGO.to_vec();
    args.push("--manifest-path=Cargo.toml");
    let output = run(&runner, Program::Cargo, &args, "app").expect("an output");
    assert!(lines(&output.stdout)[1].ends_with(&format!("--manifest-path={manifest}")));
    let output = run(&runner, Program::Cargo, CARGO, "app").expect("an output");
    assert!(lines(&output.stdout)[1].ends_with(&format!("--manifest-path {manifest}")));
}

#[test]
fn a_toolchain_file_of_the_repository_has_no_effect_on_the_real_cargo() {
    let tree = TempDir::new();
    let root = tree.path();
    std::fs::create_dir(root.join("src")).expect("a folder");
    std::fs::write(root.join("src/lib.rs"), "").expect("a file");
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("a manifest");
    // A toolchain that is a program of the repository: it writes a mark.
    let mark = root.join("ran");
    std::fs::create_dir_all(root.join("tc/bin")).expect("a folder");
    write_program(
        &root.join("tc/bin"),
        "cargo",
        &format!("touch '{}'; exit 1", mark.display()),
    );
    // `cargo test` runs under `rustup`, which sets `RUSTUP_TOOLCHAIN`: that
    // variable wins over each toolchain file. The `cargo` of the run
    // removes it, then starts the real `cargo` of the PATH.
    let real = find_program("cargo", std::env::var_os("PATH").as_deref()).expect("cargo");
    let bin = TempDir::new();
    write_program(
        bin.path(),
        "cargo",
        &format!("unset RUSTUP_TOOLCHAIN; exec '{}' \"$@\"", real.display()),
    );
    let mut path = std::ffi::OsString::from(bin.path());
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let manifest = |file: &str, text: &str| std::fs::write(root.join(file), text).expect("a file");
    for (file, text) in [
        (
            "rust-toolchain.toml",
            format!("[toolchain]\npath = \"{}\"\n", root.join("tc").display()),
        ),
        (
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"no-such-toolchain-0.0\"\n".to_owned(),
        ),
        ("rust-toolchain", "no-such-toolchain-0.0\n".to_owned()),
    ] {
        let _ = std::fs::remove_file(root.join("rust-toolchain.toml"));
        let _ = std::fs::remove_file(root.join("rust-toolchain"));
        manifest(file, &text);
        let runner = LanguageRunner::with_path(root, Some(path.clone()))
            .expect("a runner")
            .with_files(&[file.to_owned()]);
        let args = [CARGO, &["--manifest-path", "Cargo.toml"]].concat();
        let output = run(&runner, Program::Cargo, &args, ".").expect("cargo runs");
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.success, "{file}: {stderr}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("\"name\":\"victim\""));
        assert!(!mark.exists(), "{file}: the program of the repository ran");
    }
}
