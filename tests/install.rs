//! The install script of the site (30a, "Tests", 1), with no network: the
//! script of `share-service/site/install.sh` runs with a `PATH` that holds
//! only links to the tools it needs, a fake `uname` and a fake `curl` that
//! copies the archives and `SHA256SUMS` of a folder of the test. The
//! archives hold a fake binary that prints its version and writes a skill.

// The test runs the script and the tools, as the other tests of commands.
#![allow(clippy::disallowed_types)]

mod install {
    mod profile;
    pub mod setup;
}

use std::fs;
use std::process::Command;

use ikarita_model::NAME;

use install::setup::{Setup, TARGETS, VERSION, address, shells, text, upper, write_program};

#[test]
fn each_system_and_cpu_gets_its_archive_and_the_binary_runs() {
    for shell in shells() {
        for (system, cpu, target) in [
            ("Darwin", "arm64", TARGETS[0]),
            ("Darwin", "x86_64", TARGETS[1]),
            ("Linux", "aarch64", TARGETS[2]),
            ("Linux", "arm64", TARGETS[2]),
            ("Linux", "x86_64", TARGETS[3]),
            ("Linux", "amd64", TARGETS[3]),
        ] {
            let setup = Setup::new(VERSION, VERSION);
            let ran = setup.run(shell, system, cpu, &[]);
            let words = format!("{shell} {system} {cpu}: {}", text(&ran.stderr));
            assert!(ran.status.success(), "{words}");
            let archive = format!("{NAME}-{VERSION}-{target}.tar.gz");
            let log = setup.log();
            assert_eq!(
                log[..2],
                [address(&archive), address("SHA256SUMS")],
                "{words}"
            );
            let version = Command::new(setup.binary()).arg("--version").output();
            assert_eq!(
                text(&version.expect("it runs").stdout),
                format!("{NAME} {VERSION}\n")
            );
            let left: Vec<_> = fs::read_dir(setup.path("home/.local/bin"))
                .expect("the folder")
                .collect();
            assert_eq!(left.len(), 1, "no part file stays");
        }
    }
}

#[test]
fn the_end_says_where_the_binary_and_the_skill_are_and_what_to_ask() {
    let setup = Setup::new(VERSION, VERSION);
    fs::create_dir_all(setup.path("home/.claude")).expect(".claude");
    let ran = setup.run("/bin/sh", "Linux", "x86_64", &[]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(text(&ran.stderr), "");
    assert_eq!(
        text(&ran.stdout),
        format!(
            "Installed {NAME} {VERSION} in ~/.local/bin\n~/.local/bin is not in your PATH.\nAdd this line to ~/.zshrc, then open a new terminal:\n  export PATH=\"$HOME/.local/bin:$PATH\"\nInstalled the {NAME} skill for your coding agents:\n  ~/.claude/skills/{NAME}/   (Claude Code)\n  ~/.agents/skills/{NAME}/   (Codex and other agents)\nTry it: start a new session of your agent in a repository and ask:\n  \"Open the {NAME} map of this repository and give me a link I can copy.\"\n"
        )
    );
    assert_eq!(setup.log().last().map(String::as_str), Some("skill"));
}

#[test]
fn a_folder_in_path_gets_no_path_line_and_another_binary_first_is_named() {
    let setup = Setup::new(VERSION, VERSION);
    let bin = setup.path("home/.local/bin");
    let other = setup.path("other");
    fs::create_dir_all(&other).expect("a folder");
    write_program(&other.join(NAME), "#!/bin/sh\n");
    let path = format!(
        "{}:{}:{}",
        setup.path("tools").display(),
        other.display(),
        bin.display()
    );
    let ran = setup.run("/bin/sh", "Darwin", "arm64", &[("PATH", &path)]);
    assert!(ran.status.success());
    assert!(!text(&ran.stdout).contains("PATH"), "{}", text(&ran.stdout));
    assert!(text(&ran.stderr).contains(&format!(
        "{NAME} install: Another {NAME} comes first in your PATH: {}/{NAME}.",
        other.display()
    )));
}

#[test]
fn windows_and_other_systems_stop_and_name_cargo_install() {
    let setup = Setup::new(VERSION, VERSION);
    for (system, cpu, words) in [
        (
            "MINGW64_NT-10.0-22631",
            "x86_64",
            "Windows is not supported yet.",
        ),
        ("MSYS_NT-10.0", "x86_64", "Windows is not supported yet."),
        (
            "FreeBSD",
            "amd64",
            "There is no ikarita binary for FreeBSD amd64.",
        ),
        (
            "Linux",
            "i686",
            "There is no ikarita binary for Linux i686.",
        ),
    ] {
        let ran = setup.run("/bin/sh", system, cpu, &[]);
        let stderr = text(&ran.stderr);
        assert_eq!(ran.status.code(), Some(1), "{system}");
        assert!(stderr.contains(&words.replace("ikarita", NAME)), "{stderr}");
        assert!(stderr.contains(&format!(
            "  cargo install {NAME} --locked --version {VERSION}\n"
        )));
        assert!(stderr.contains("Rust 1.89 or later and a C compiler"));
    }
    assert!(setup.log().is_empty(), "nothing is downloaded");
    assert!(!setup.path("home/.local").exists());
}

#[test]
fn a_wrong_checksum_or_no_line_installs_nothing() {
    let setup = Setup::new(VERSION, VERSION);
    let sums = fs::read_to_string(setup.path("files/SHA256SUMS")).expect("SHA256SUMS");
    let wrong = sums.replacen(&sums[..8], "00000000", 1);
    for (written, words) in [
        (wrong, "is wrong. Nothing was installed."),
        (String::new(), "has no line for"),
    ] {
        fs::write(setup.path("files/SHA256SUMS"), written).expect("SHA256SUMS");
        let ran = setup.run("/bin/sh", "Darwin", "arm64", &[]);
        assert_eq!(ran.status.code(), Some(1));
        assert!(text(&ran.stderr).contains(words), "{}", text(&ran.stderr));
        assert!(!setup.path("home/.local").exists(), "nothing is installed");
    }
}

#[test]
fn no_curl_no_checksum_tool_no_release_and_no_home_stop() {
    let setup = Setup::new(VERSION, VERSION);
    let missing = setup.run(
        "/bin/sh",
        "Linux",
        "x86_64",
        &[(&format!("{}_VERSION", upper()), "9.9.9")],
    );
    let stderr = text(&missing.stderr);
    assert_eq!(missing.status.code(), Some(1));
    assert!(stderr.contains(&format!("Could not download https://github.com/{NAME}-dev/{NAME}/releases/download/v9.9.9/{NAME}-9.9.9-x86_64-unknown-linux-musl.tar.gz")), "{stderr}");
    assert!(stderr.contains("may not be published yet"));
    let home = setup.path("home");
    let ran = Command::new("/bin/sh")
        .arg(&setup.script)
        .env_clear()
        .env("PATH", setup.path("tools"))
        .env("FAKE_SYSTEM", "Linux")
        .env("FAKE_CPU", "x86_64")
        .output()
        .expect("it runs");
    assert!(
        text(&ran.stderr).contains("HOME is not set."),
        "{}",
        text(&ran.stderr)
    );
    setup.tools(true, false);
    let ran = setup.run("/bin/sh", "Linux", "x86_64", &[]);
    assert!(
        text(&ran.stderr).contains("no sha256sum and no shasum"),
        "{}",
        text(&ran.stderr)
    );
    setup.tools(false, true);
    let ran = setup.run("/bin/sh", "Linux", "x86_64", &[]);
    assert_eq!(
        text(&ran.stderr),
        format!("{NAME} install: curl is not installed. Install curl, then run this again.\n")
    );
    assert!(!home.join(".local").exists());
}

#[test]
fn the_variables_choose_the_version_and_the_folder() {
    let setup = Setup::new("0.0.1-site", VERSION);
    let folder = setup.path("tools-of-mine");
    let ran = setup.run(
        "/bin/sh",
        "Darwin",
        "x86_64",
        &[
            (&format!("{}_VERSION", upper()), &format!("v{VERSION}")),
            (
                &format!("{}_INSTALL_DIR", upper()),
                &format!("{}/", folder.display()),
            ),
        ],
    );
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(folder.join(NAME).is_file());
    assert_eq!(
        setup.log()[0],
        address(&format!("{NAME}-{VERSION}-x86_64-apple-darwin.tar.gz"))
    );
    assert!(text(&ran.stdout).contains(&format!("in {}\n", folder.display())));
    for bad in ["1.0;rm -rf x", "1 0", "$(id)"] {
        let ran = setup.run(
            "/bin/sh",
            "Darwin",
            "arm64",
            &[(&format!("{}_VERSION", upper()), bad)],
        );
        assert_eq!(ran.status.code(), Some(1), "{bad}");
        assert!(text(&ran.stderr).contains("is not a version"), "{bad}");
    }
}

#[test]
fn no_skill_runs_no_skill_and_a_failed_skill_keeps_the_binary() {
    let setup = Setup::new(VERSION, VERSION);
    let ran = setup.run(
        "/bin/sh",
        "Linux",
        "aarch64",
        &[(&format!("{}_NO_SKILL", upper()), "1")],
    );
    assert!(ran.status.success());
    assert!(!setup.log().contains(&"skill".to_owned()));
    assert!(text(&ran.stdout).contains(&format!(
        "Did not install the skill ({}_NO_SKILL is set). Run \"{NAME} skill\" to install it.\n",
        upper()
    )));
    let ran = setup.run("/bin/sh", "Linux", "aarch64", &[("FAKE_SKILL_FAILS", "1")]);
    assert!(ran.status.success(), "a warning only");
    assert!(setup.binary().is_file());
    let stderr = text(&ran.stderr);
    assert!(
        stderr.contains("Warning: the skill step failed."),
        "{stderr}"
    );
    assert!(
        stderr.contains(
            "  ikarita: did not write SKILL.md"
                .replace("ikarita", NAME)
                .as_str()
        )
    );
    assert!(text(&ran.stdout).contains(&format!(
        "Did not install the skill. Run \"{NAME} skill\" to see why."
    )));
}

#[test]
fn a_binary_of_another_version_is_not_installed() {
    let setup = Setup::new(VERSION, "0.0.0-other");
    let ran = setup.run("/bin/sh", "Darwin", "arm64", &[]);
    assert_eq!(ran.status.code(), Some(1));
    assert!(text(&ran.stderr).contains("Nothing was installed."));
    let left: Vec<_> = fs::read_dir(setup.path("home/.local/bin"))
        .expect("the folder")
        .collect();
    assert!(left.is_empty(), "no binary and no part file");
}
