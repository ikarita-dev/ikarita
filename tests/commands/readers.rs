//! The errors of the readers through the commands (10d, "The errors of
//! the readers"): `map` and `check` give them, with exit 2, and write
//! nothing.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::executable::write_executable;
use super::harness::TestRepo;
use super::messages::assert_error;

/// A folder of the PATH with only a `git` that runs the real git, so that
/// `cargo` and `go` are not found.
fn only_git(repo: &TestRepo) -> OsString {
    let real = std::env::var_os("PATH").unwrap_or_default();
    let git = ikarita_exec::find_program("git", Some(&real)).expect("git");
    let bin = repo.folder().join("tmp/only-git");
    fs::create_dir_all(&bin).expect("a folder");
    write_executable(
        &bin.join("git"),
        format!("#!/bin/sh\nexec '{}' \"$@\"\n", git.display()),
    );
    bin.into_os_string()
}

fn both(repo: &TestRepo, env: &[(&str, &OsString)], code: &str, message: &str) {
    for command in ["map", "check"] {
        let text = repo.run_with(&[command], env);
        let json = repo.run_with(&[command, "--json"], env);
        assert_error(&text, &json, code, message);
    }
    assert!(repo.map_folder().is_empty(), "a map file was written");
}

/// A map of Rust code needs no `cargo`, also not one that answers (04a).
#[test]
fn rust_code_needs_no_cargo() {
    let repo = TestRepo::with_example("rust-one-crate");
    let bin = only_git(&repo);
    assert_eq!(repo.run_with(&["map"], &[("PATH", &bin)]).code, Some(0));
    let pages = repo.map_folder();
    write_executable(
        &repo.folder().join("tmp/only-git/cargo"),
        "#!/bin/sh\nexit 1\n",
    );
    assert_eq!(repo.run_with(&["check"], &[("PATH", &bin)]).code, Some(0));
    assert!(repo.map_folder() == pages);
}

/// The commands map a repository whose `go.mod` asks for a newer Go, and
/// say how they read it (05a, "When go cannot answer").
#[test]
fn a_newer_go_is_a_warning() {
    let repo = TestRepo::with_example("go-newer-version");
    let warning = "ikarita: go.mod needs go 1.999.0, and the go here is older. ikarita read the packages from the files and downloaded nothing. The map has each package, but go did not check the list.";
    for command in ["map", "check"] {
        let output = repo.run_with(&[command], &[]);
        assert_eq!(output.code, Some(0), "{command}");
        let errors = output.stderr;
        assert!(errors.contains(warning), "{command}: {errors}");
    }
}

/// One file that cannot be read never stops a command, and never makes the
/// check of a person red: the terminal says what to repair (D986, D1010 to
/// D1012).
#[test]
fn a_manifest_that_cannot_be_read_is_a_warning() {
    let cases = [
        (
            "rust-broken-manifest",
            "Cargo.toml:5 (",
            "), so its crate is not on the map. Repair the file, and it comes back.",
        ),
        (
            "go-broken-manifest",
            "go.mod:5 (unknown directive: requirez",
            "), so its Go module is not on the map. Repair the file, and it comes back.",
        ),
        (
            "wrangler-duplicate-binding",
            "wrangler.toml:9 (the binding name DB is two times in d1_databases",
            "), so its data stores and jobs are not on the map. Repair the file, and they come back.",
        ),
    ];
    for (name, start, end) in cases {
        let repo = TestRepo::with_example(name);
        for command in ["map", "check"] {
            let output = repo.run_with(&[command], &[]);
            assert_eq!(output.code, Some(0), "{name} {command}: {output:?}");
            let line = output
                .stderr
                .lines()
                .find(|line| line.contains("cannot read"))
                .unwrap_or_default();
            assert!(
                line.starts_with(&format!("ikarita: cannot read {start}")),
                "{name} {command}: {line}"
            );
            assert!(line.ends_with(end), "{name} {command}: {line}");
        }
        let json = repo.run_with(&["check", "--json"], &[]);
        assert!(json.stdout.contains("\"code\": \"manifest-unread\""));
    }
}

#[test]
fn command_failed() {
    let repo = TestRepo::with_example("go-root-module");
    let bin = only_git(&repo);
    write_executable(
        &repo.folder().join("tmp/only-git/go"),
        "#!/bin/sh\n[ \"$2\" = -m ] && echo '{\"Path\":\"example.com/inventory\"}' || echo 'not JSON'\n",
    );
    both(
        &repo,
        &[("PATH", &bin)],
        "command-failed",
        "\"go list\" failed in the root of the repository: its output is not valid JSON. Run the command again; if it fails again, run \"go list\" in that folder to see why.",
    );
}

#[test]
fn nothing_to_map() {
    let repo = TestRepo::new();
    repo.write("README.md", "# Only text\n");
    repo.commit_all();
    both(
        &repo,
        &[],
        "nothing-to-map",
        "found no Cargo.toml, go.mod or Wrangler file and no TypeScript, JavaScript, Ruby, PHP or Python app in this repository, outside the folders that ikarita skips (testdata, node_modules, target, vendor, and names that start with \".\"). ikarita v0 maps Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code.",
    );
}

/// A `Gemfile` that only installs tools gives no App (27a), as a
/// `package.json` that only holds a linter (D236): nothing to map, and the
/// message names Ruby (D460).
#[test]
fn a_gemfile_of_tools_only_is_nothing_to_map() {
    let repo = TestRepo::new();
    repo.write(
        "Gemfile",
        "source \"https://rubygems.org\"\n\ngem \"jekyll\"\n",
    );
    repo.write("_config.yml", "title: A site\n");
    repo.commit_all();
    both(
        &repo,
        &[],
        "nothing-to-map",
        "found no Cargo.toml, go.mod or Wrangler file and no TypeScript, JavaScript, Ruby, PHP or Python app in this repository, outside the folders that ikarita skips (testdata, node_modules, target, vendor, and names that start with \".\"). ikarita v0 maps Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code.",
    );
}

/// Two parts get the same stable name only in the cases of 02d: here a
/// folder name equal to a `script_name` of a Durable Object.
#[test]
fn same_stable_name() {
    let repo = TestRepo::new();
    for (path, text) in super::harness::ONE_NAME {
        repo.write(path, text);
    }
    repo.commit_all();
    both(
        &repo,
        &[],
        "same-stable-name",
        "two parts have the stable name durable-object:Cart@x: x/wrangler.toml:2 and y/wrangler.toml:2. Rename the folder or the file of one of them, then run the command again.",
    );
}

/// A Wrangler file that cannot be read gives `read-failed` (10d), as a
/// Rust file or a Go file does, not `internal`.
#[test]
fn a_wrangler_file_that_cannot_be_read() {
    let repo = TestRepo::with_example("wrangler-all-kinds");
    let path = repo.root.join("wrangler.toml");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("a mode");
    if fs::read(&path).is_ok() {
        super::harness::note("the user can read a file with mode 000 (root)");
        return;
    }
    both(
        &repo,
        &[],
        "read-failed",
        "wrangler.toml cannot be read (Permission denied). Check the file and its permissions, then run the command again.",
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("a mode");
}

/// A Go file that cannot be read gives `read-failed` (10d), not
/// `internal`.
#[test]
fn a_go_file_that_cannot_be_read() {
    let repo = TestRepo::with_example("go-root-module");
    let path = repo.root.join("inventory.go");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("a mode");
    if fs::read(&path).is_ok() {
        super::harness::note("the user can read a file with mode 000 (root)");
        return;
    }
    for command in ["map", "check"] {
        let ran = repo.run(&[command]);
        assert_eq!(ran.code, Some(2), "{}", ran.stderr);
        assert!(
            ran.stderr
                .starts_with("ikarita: inventory.go cannot be read (Permission denied)."),
            "{}",
            ran.stderr
        );
    }
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("a mode");
}

/// 19e, "Checks with no example": the TypeScript and JavaScript reader
/// runs no program and no code of the repository. The PATH has only `git`:
/// no `node`, `npm` or `npx`; a `next.config.js` and an `.npmrc` would
/// write a file if a program ran them.
#[test]
fn the_javascript_reader_runs_no_program_and_no_code() {
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "shop", "dependencies": { "next": "16" }, "scripts": { "prepare": "node -e \"require('fs').writeFileSync('ran.txt', 'x')\"" } }"#,
    );
    repo.write(
        "next.config.js",
        "require('fs').writeFileSync('ran.txt', 'x');\nmodule.exports = {};\n",
    );
    repo.write(".npmrc", "onload-script=./next.config.js\n");
    repo.write(
        "app/page.tsx",
        "export default function Page() { return null; }\n",
    );
    repo.commit_all();
    let path = only_git(&repo);
    let ran = repo.run_with(&["map"], &[("PATH", &path)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(!repo.folder().join("ran.txt").exists());
    assert!(repo.read("docs/ikarita/README.md").contains("js-app"));
}
