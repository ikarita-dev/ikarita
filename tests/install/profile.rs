//! The file that the `PATH` line of the install script names, for each shell
//! and system (30a, "Tests", 1; D699).

use std::fs;

use super::setup::{Setup, VERSION, shells, text};

/// The `PATH` line names the file that a new terminal window reads: a login
/// shell on macOS, where bash reads the first of its three files, and no
/// login shell on Linux (30a, D699).
#[test]
fn the_path_line_names_the_file_that_a_new_window_reads() {
    let export = "\n  export PATH=\"$HOME/.local/bin:$PATH\"\n";
    let fish = "\n  fish_add_path \"$HOME/.local/bin\"\n";
    let add = |file: &str| format!("Add this line to {file}, then open a new terminal:{export}");
    for shell in shells() {
        // The system, the shell of the person, the files that are there.
        for (system, login, files, expected) in [
            ("Darwin", "/bin/zsh", vec![], add("~/.zshrc")),
            ("Linux", "/usr/bin/zsh", vec![], add("~/.zshrc")),
            ("Darwin", "/bin/bash", vec![], add("~/.bash_profile")),
            (
                "Darwin",
                "/bin/bash",
                vec![".bashrc"],
                add("~/.bash_profile"),
            ),
            ("Darwin", "/bin/bash", vec![".profile"], add("~/.profile")),
            (
                "Darwin",
                "/bin/bash",
                vec![".bash_login", ".profile"],
                add("~/.bash_login"),
            ),
            (
                "Darwin",
                "/opt/homebrew/bin/bash",
                vec![".bash_profile", ".profile"],
                add("~/.bash_profile"),
            ),
            ("Linux", "/bin/bash", vec![".profile"], add("~/.bashrc")),
            (
                "Darwin",
                "/opt/homebrew/bin/fish",
                vec![],
                format!("Run this line once, then open a new terminal:{fish}"),
            ),
            ("Linux", "/bin/dash", vec![], add("~/.profile")),
        ] {
            let setup = Setup::new(VERSION, VERSION);
            for file in &files {
                fs::write(setup.path("home").join(file), "# mine\n").expect("a file");
            }
            let ran = setup.run(shell, system, "arm64", &[("SHELL", login)]);
            let stdout = text(&ran.stdout);
            assert!(ran.status.success(), "{}", text(&ran.stderr));
            assert!(
                stdout.contains(&expected),
                "{shell} {system} {login} {files:?}: {stdout}"
            );
            // The script changes no file of the shell.
            for file in &files {
                let kept = fs::read_to_string(setup.path("home").join(file));
                assert_eq!(kept.expect("the file"), "# mine\n");
            }
        }
        let setup = Setup::new(VERSION, VERSION);
        let folder = setup.path("home/dots");
        let ran = setup.run(
            shell,
            "Darwin",
            "arm64",
            &[("ZDOTDIR", &folder.to_string_lossy())],
        );
        assert!(text(&ran.stdout).contains(&add("~/dots/.zshrc")));
    }
}
