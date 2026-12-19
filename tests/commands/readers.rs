//! The errors of the readers through the commands (10d, "The errors of
//! the readers"): `map` and `check` give them, with exit 2, and write
//! nothing.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::executable::write_executable;
use super::harness::{TestRepo, example};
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

#[test]
fn missing_command() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = only_git(&repo);
    both(
        &repo,
        &[("PATH", &path)],
        "missing-command",
        "the command \"cargo\" is needed for Cargo.toml and was not found. Install Rust from https://rustup.rs, then run the command again.",
    );
    let repo = TestRepo::with_example("go-root-module");
    let path = only_git(&repo);
    both(
        &repo,
        &[("PATH", &path)],
        "missing-command",
        "the command \"go\" is needed for go.mod and was not found. Install Go from https://go.dev/dl, then run the command again.",
    );
}

#[test]
fn broken_manifest() {
    for name in [
        "rust-broken-manifest",
        "go-broken-manifest",
        "wrangler-broken-file",
    ] {
        let repo = TestRepo::with_example(name);
        let expected =
            fs::read_to_string(example(name).join("expected/error.txt")).expect("error.txt");
        let first = expected.lines().next().unwrap_or_default();
        let message = first.strip_prefix("ikarita: ").unwrap_or(first);
        both(&repo, &[], "broken-manifest", message);
    }
}

#[test]
fn command_failed() {
    let repo = TestRepo::with_example("rust-one-crate");
    let bin = only_git(&repo);
    write_executable(
        &repo.folder().join("tmp/only-git/cargo"),
        "#!/bin/sh\necho 'this is not JSON'\n",
    );
    both(
        &repo,
        &[("PATH", &bin)],
        "command-failed",
        "\"cargo metadata\" failed in the root of the repository: its output is not valid JSON. Run the command again; if it fails again, run \"cargo metadata\" in that folder to see why.",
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
        "found no Cargo.toml, go.mod or Wrangler file and no TypeScript, JavaScript or Ruby app in this repository, outside the folders that ikarita skips (testdata, node_modules, target, vendor, and names that start with \".\"). ikarita v0 maps Rust, Go, TypeScript, JavaScript and Ruby code.",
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
        "found no Cargo.toml, go.mod or Wrangler file and no TypeScript, JavaScript or Ruby app in this repository, outside the folders that ikarita skips (testdata, node_modules, target, vendor, and names that start with \".\"). ikarita v0 maps Rust, Go, TypeScript, JavaScript and Ruby code.",
    );
}

/// Two parts get the same stable name only in the cases of 02d: here a
/// folder name equal to a `script_name` of a Durable Object.
#[test]
fn same_stable_name() {
    let repo = TestRepo::new();
    repo.write(
        "x/wrangler.toml",
        "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\n",
    );
    repo.write(
        "y/wrangler.toml",
        "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\nscript_name = \"x\"\n",
    );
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

/// 19e, "Checks with no example": 1 000 files with 5 imports each. The limit
/// only finds work that grows much faster than the files: this is the debug
/// build, next to other tests, on any runner. The goal of 1 second is
/// measured in the release build (19a, "The speed").
#[test]
fn a_thousand_javascript_files_have_their_map_in_time() {
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "react": "19" } }"#,
    );
    for n in 0..1_000 {
        let imports: String = (1..=5)
            .map(|k| {
                let to = (n + k * k) % 1_000;
                format!("import {{ f{to} }} from \"../d{}/f{to}\";\n", to % 20)
            })
            .collect();
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!("// File {n}.\n\n{imports}export const f{n} = 1;\n"),
        );
    }
    repo.commit_all();
    let start = std::time::Instant::now();
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let time = start.elapsed();
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(time.as_secs() < 30, "the map took {time:?}");
}

/// 21d, "The speed" (D289): 1 000 files, each with an import of a package
/// of the catalog and a read of a variable, in the time of the test above.
#[test]
fn a_thousand_javascript_files_with_packages_of_the_catalog_have_their_map_in_time() {
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "stripe": "^14.2.0" } }"#,
    );
    for n in 0..1_000 {
        let to = (n + 1) % 1_000;
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!(
                "// File {n}.\n\nimport Stripe from \"stripe\";\nimport {{ f{to} }} from \"../d{}/f{to}\";\n\nexport const f{n} = new Stripe(process.env.STRIPE_SECRET_KEY ?? \"\");\n",
                to % 20
            ),
        );
    }
    repo.commit_all();
    let start = std::time::Instant::now();
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let time = start.elapsed();
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(time.as_secs() < 30, "the map took {time:?}");
}

/// 22d, "The speed" (D318): 1 000 files of about 5 KB in a website, each
/// with a constant address, a `fetch` of it and a `fetch` of a path, in
/// the time of the tests above.
#[test]
fn a_thousand_javascript_files_with_addresses_and_path_calls_have_their_map_in_time() {
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "vite": "7" } }"#,
    );
    repo.write(
        "index.html",
        "<script type=\"module\" src=\"/src/d0/f0.ts\"></script>\n",
    );
    let filler: String = (0..110)
        .map(|k| format!("export const value{k} = \"a text of the file {k}\";\n"))
        .collect();
    for n in 0..1_000 {
        let to = (n + 1) % 1_000;
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!(
                "// File {n}.\n\nimport {{ f{to} }} from \"../d{}/f{to}\";\n\nconst API = \"https://api{n}.acme.dev\";\nexport const f{n} = () => fetch(`${{API}}/items/${{f{to}}}`);\nexport const g{n} = () => fetch(\"/api/items?limit=5\");\n{filler}",
                to % 20
            ),
        );
    }
    repo.commit_all();
    let start = std::time::Instant::now();
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let time = start.elapsed();
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(time.as_secs() < 30, "the map took {time:?}");
}
