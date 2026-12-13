//! The streams (10a, 10e "Streams"): colour only on a terminal, never
//! with `NO_COLOR` or `TERM=dumb`; a standard input that never closes; a
//! closed standard output; and the same results with no network (Linux).

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::harness::{Ran, TestRepo, ran};

const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";

/// Runs the binary on a pseudo-terminal with the program `script`: both
/// streams are the terminal. Gives what the terminal shows.
fn on_terminal(repo: &TestRepo, args: &[&str], env: &[(&str, &str)]) -> String {
    let base = repo.command(args);
    let binary = base.get_program().to_owned();
    let mut command = Command::new("script");
    if cfg!(target_os = "macos") {
        command.arg("-q").arg("/dev/null").arg(&binary).args(args);
    } else {
        let line = std::iter::once(binary.to_string_lossy().into_owned())
            .chain(args.iter().map(|arg| (*arg).to_owned()))
            .map(|word| format!("'{word}'"))
            .collect::<Vec<_>>()
            .join(" ");
        command.arg("-qec").arg(line).arg("/dev/null");
    }
    command.env_clear();
    for (key, value) in base.get_envs() {
        if let Some(value) = value {
            command.env(key, value);
        }
    }
    command.env("TERM", "xterm");
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command
        .current_dir(&repo.root)
        .stdin(Stdio::null())
        .output()
        .expect("script runs");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn with_foreign_file() -> TestRepo {
    let repo = TestRepo::with_example("rust-one-crate");
    repo.write("docs/ikarita/notes.txt", "a person wrote it\n");
    repo
}

#[test]
fn colour_only_on_a_terminal() {
    let repo = with_foreign_file();
    let shown = on_terminal(&repo, &["map", "--dry-run"], &[]);
    assert!(
        shown.contains(&format!("{YELLOW}ikarita:\x1b[0m docs/ikarita/notes.txt")),
        "{shown:?}"
    );
    let shown = on_terminal(&repo, &["map", "--bogus"], &[]);
    assert!(
        shown.contains(&format!("{RED}ikarita:\x1b[0m unknown option")),
        "{shown:?}"
    );
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.write(
        "docs/ikarita/README.md",
        "---\nx-ikarita-format: \"1\"\n---\n",
    );
    let shown = on_terminal(&repo, &["check"], &[]);
    assert!(
        shown.contains(&format!("{RED}different\x1b[0m docs/ikarita/README.md")),
        "{shown:?}"
    );
    assert!(
        shown.contains(&format!("{RED}foreign\x1b[0m   docs/ikarita/notes.txt")),
        "{shown:?}"
    );
    let shown = on_terminal(&repo, &["check"], &[("NO_COLOR", "")]);
    assert!(shown.contains(RED), "an empty NO_COLOR keeps the colour");
    for env in [("NO_COLOR", "1"), ("TERM", "dumb")] {
        for args in [&["map", "--dry-run"][..], &["map", "--bogus"], &["check"]] {
            let shown = on_terminal(&repo, args, &[env]);
            assert!(!shown.contains('\x1b'), "{env:?} {args:?}: {shown:?}");
        }
    }
    // Not a terminal: no colour, also in JSON.
    for args in [
        &["map", "--dry-run"][..],
        &["map", "--bogus"],
        &["check"],
        &["check", "--json"],
    ] {
        let ran = repo.run(args);
        assert!(
            !ran.stdout.contains('\x1b') && !ran.stderr.contains('\x1b'),
            "{args:?}"
        );
    }
}

#[test]
fn a_standard_input_that_never_closes() {
    let repo = TestRepo::with_example("rust-one-crate");
    for args in [&["map", "--dry-run"][..], &["map"], &["check"]] {
        let mut child = repo
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the binary starts");
        let input = child.stdin.take();
        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().expect("a wait") {
                break Some(status);
            }
            if start.elapsed() > Duration::from_secs(60) {
                let _ = child.kill();
                break None;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        drop(input);
        assert_eq!(status.and_then(|status| status.code()), Some(0), "{args:?}");
    }
}

#[test]
fn a_closed_standard_output_stops_with_exit_2_and_no_message() {
    let repo = TestRepo::with_example("example-shop");
    let mut child = repo
        .command(&["map", "--dry-run", "--json"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    drop(child.stdout.take());
    let output = child.wait_with_output().expect("a wait");
    let ran: Ran = ran(output);
    assert_eq!(ran.code, Some(2));
    assert_eq!(ran.stderr, "");
}

/// On Linux, `map` and `check` give the same results in a network
/// namespace with no network (16b). In CI (`CI=true`) the test fails when
/// the system gives no namespace to the user; elsewhere it writes a note
/// that the log shows, and does not run.
#[test]
fn the_same_results_with_no_network() {
    if !cfg!(target_os = "linux") {
        super::harness::note("the test with no network runs only on Linux");
        return;
    }
    let allowed = Command::new("unshare")
        .args(["--net", "--map-root-user", "true"])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if !allowed {
        assert!(
            std::env::var_os("CI").is_none_or(|value| value != "true"),
            "CI gives no network namespace to the user: run \
             \"sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0\" first (16b)"
        );
        super::harness::note("this system gives no network namespace to the user");
        return;
    }
    let repo = TestRepo::with_example("example-shop");
    let offline = |args: &[&str]| {
        let base = repo.command(args);
        let mut command = Command::new("unshare");
        command
            .args(["--net", "--map-root-user"])
            .arg(base.get_program())
            .args(args)
            .env_clear()
            .current_dir(&repo.root);
        for (key, value) in base.get_envs() {
            if let Some(value) = value {
                command.env(key, value);
            }
        }
        ran(command.output().expect("unshare runs"))
    };
    for args in [&["map", "--dry-run", "--json"][..], &["check", "--json"]] {
        let without = offline(args);
        let with = repo.run(args);
        assert_eq!(without.code, with.code, "{args:?}: {}", without.stderr);
        assert_eq!(without.stdout, with.stdout, "{args:?}");
    }
    assert_eq!(offline(&["map"]).code, Some(0));
    assert_eq!(offline(&["check"]).code, Some(0));
}
