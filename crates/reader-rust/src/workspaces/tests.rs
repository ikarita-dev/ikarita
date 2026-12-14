use std::sync::Mutex;

use ikarita_model::{RunError, RunOutput};

use super::*;

/// A runner that gives one fixed answer for each manifest and records the
/// calls.
struct Fake {
    answers: Vec<(&'static str, Result<RunOutput, RunError>)>,
    calls: Mutex<Vec<(Vec<String>, String)>>,
}

impl CommandRunner for Fake {
    fn run(&self, _: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((args.clone(), folder.to_string()));
        }
        let manifest = args.last().cloned().unwrap_or_default();
        self.answers
            .iter()
            .find(|(path, _)| manifest == format!("/repo/{path}"))
            .map_or_else(
                || Err(RunError::Internal { message: manifest }),
                |(_, answer)| answer.clone(),
            )
    }
}

/// The error of cargo 1.100.1 for a package that its workspace does not include.
fn not_a_member(current: &str, workspace: &str) -> String {
    format!(
        "error: current package believes it's in a workspace when it's not:\n\
         current:   {current}\nworkspace: {workspace}\n\n\
         this may be fixable by adding `x` to the `workspace.members` array of the manifest \
         located at: {workspace}\n"
    )
}

fn ok(json: &str) -> Result<RunOutput, RunError> {
    Ok(RunOutput {
        stdout: json.as_bytes().to_vec(),
        stderr: Vec::new(),
        success: true,
    })
}

fn refused(stderr: &str) -> Result<RunOutput, RunError> {
    Ok(RunOutput {
        stdout: Vec::new(),
        stderr: stderr.as_bytes().to_vec(),
        success: false,
    })
}

fn metadata(root: &str, manifests: &[&str]) -> String {
    let packages: Vec<String> = manifests
        .iter()
        .map(|manifest| {
            format!(
                r#"{{"name":"p","manifest_path":"/repo/{manifest}","description":null,"targets":[],"dependencies":[],"id":"x","version":"1.0.0"}}"#
            )
        })
        .collect();
    format!(
        r#"{{"workspace_root":"{root}","packages":[{}],"target_directory":"/repo/target"}}"#,
        packages.join(",")
    )
}

fn run(
    fake: &Fake,
    candidates: &[&str],
) -> Result<(Vec<Workspace>, Vec<NotLookedFor>), ReaderError> {
    run_with(fake, candidates, &|path: &str| {
        (path == "Cargo.toml").then(|| "[workspace]\nmembers = [\"crates/*\"]\n".to_owned())
    })
}

fn run_with(
    fake: &Fake,
    candidates: &[&str],
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<(Vec<Workspace>, Vec<NotLookedFor>), ReaderError> {
    let tree = Tree {
        root: PathBuf::from("/repo"),
        files: Vec::new(),
    };
    let candidates: Vec<String> = candidates.iter().map(|path| (*path).to_owned()).collect();
    workspaces(&tree, fake, &Paths::new(&tree.root), &candidates, read)
}

fn fake(answers: Vec<(&'static str, Result<RunOutput, RunError>)>) -> Fake {
    Fake {
        answers,
        calls: Mutex::new(Vec::new()),
    }
}

#[test]
fn one_call_for_a_workspace_and_one_for_an_excluded_package() {
    let fake = fake(vec![
        (
            "Cargo.toml",
            ok(&metadata(
                "/repo",
                &["crates/a/Cargo.toml", "crates/b/Cargo.toml"],
            )),
        ),
        (
            "crates/old/Cargo.toml",
            ok(&metadata("/repo/crates/old", &["crates/old/Cargo.toml"])),
        ),
        (
            "tools/orphan/Cargo.toml",
            refused(&not_a_member("tools/orphan/Cargo.toml", "Cargo.toml")),
        ),
    ]);
    let (kept, entries) = run(
        &fake,
        &[
            "Cargo.toml",
            "crates/a/Cargo.toml",
            "crates/b/Cargo.toml",
            "crates/old/Cargo.toml",
            "tools/orphan/Cargo.toml",
        ],
    )
    .unwrap_or_default();
    let roots: Vec<&str> = kept
        .iter()
        .map(|workspace| workspace.root.as_str())
        .collect();
    assert_eq!(roots, ["", "crates/old"]);
    assert_eq!(
        entries,
        vec![NotLookedFor {
            text: NOT_INCLUDED.to_owned(),
            place: Some(Place::file("tools/orphan/Cargo.toml")),
        }]
    );
    let calls = fake
        .calls
        .lock()
        .map(|calls| calls.clone())
        .unwrap_or_default();
    assert_eq!(calls.len(), 3);
    assert_eq!(
        calls[1],
        (
            [
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--offline",
                "--manifest-path",
                "/repo/crates/old/Cargo.toml"
            ]
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect(),
            "crates/old".to_owned()
        )
    );
}

#[test]
fn a_refused_manifest_with_no_workspace_above_is_broken() {
    let fake = fake(vec![(
        "a/Cargo.toml",
        refused("error: failed to parse manifest at `a/Cargo.toml`\n"),
    )]);
    assert_eq!(
        run(&fake, &["a/Cargo.toml"]).err(),
        Some(ReaderError::BrokenManifest {
            path: "a/Cargo.toml".to_owned(),
            line: None,
            message: "error: failed to parse manifest at `a/Cargo.toml`\n".to_owned(),
        })
    );
}

#[test]
fn a_workspace_outside_the_tree_is_broken() {
    let fake = fake(vec![(
        "Cargo.toml",
        ok(&metadata("/elsewhere", &["Cargo.toml"])),
    )]);
    assert_eq!(
        run(&fake, &["Cargo.toml"]).err(),
        Some(ReaderError::BrokenManifest {
            path: "Cargo.toml".to_owned(),
            line: None,
            message: OUTSIDE.to_owned(),
        })
    );
}

#[test]
fn output_that_is_not_json_is_a_failed_command() {
    let fake = fake(vec![("x/Cargo.toml", ok("not json"))]);
    let error = run(&fake, &["x/Cargo.toml"]).err();
    assert!(matches!(
        error,
        Some(ReaderError::CommandFailed { ref command, ref folder, .. })
            if command == "cargo metadata" && folder.as_str() == "x"
    ));
}

#[test]
fn a_missing_cargo_names_the_candidate() {
    let fake = fake(vec![(
        "Cargo.toml",
        Err(RunError::MissingCommand {
            command: Program::Cargo,
        }),
    )]);
    assert_eq!(
        run(&fake, &["Cargo.toml"]).err(),
        Some(ReaderError::MissingCommand {
            command: Program::Cargo,
            needed_for: "Cargo.toml".to_owned(),
        })
    );
}

#[test]
fn a_broken_manifest_under_a_root_package_is_broken() {
    let fake = fake(vec![
        ("Cargo.toml", ok(&metadata("/repo", &["Cargo.toml"]))),
        (
            "sub/Cargo.toml",
            refused("error: failed to parse manifest at `sub/Cargo.toml`\n"),
        ),
    ]);
    let root_package =
        |path: &str| (path == "Cargo.toml").then(|| "[package]\nname = \"p\"\n".to_owned());
    let made = run_with(&fake, &["Cargo.toml", "sub/Cargo.toml"], &root_package);
    assert!(matches!(
        made,
        Err(ReaderError::BrokenManifest { ref path, .. }) if path == "sub/Cargo.toml"
    ));
}

#[test]
fn the_error_of_cargo_about_a_workspace_is_a_package_outside_its_workspace() {
    let fake = fake(vec![
        ("Cargo.toml", ok(&metadata("/repo", &["Cargo.toml"]))),
        (
            "sub/Cargo.toml",
            refused(&not_a_member("sub/Cargo.toml", "Cargo.toml")),
        ),
    ]);
    let workspace = |path: &str| {
        (path == "Cargo.toml").then(|| "[package]\nname = \"p\"\n[workspace]\n".to_owned())
    };
    let (_, entries) =
        run_with(&fake, &["Cargo.toml", "sub/Cargo.toml"], &workspace).unwrap_or_default();
    assert_eq!(entries.len(), 1);
    // The same error with no workspace above: a broken manifest.
    let no_file = |_: &str| None;
    let made = run_with(&fake, &["Cargo.toml", "sub/Cargo.toml"], &no_file);
    assert!(matches!(
        made,
        Err(ReaderError::BrokenManifest { ref path, .. }) if path == "sub/Cargo.toml"
    ));
}

#[test]
fn a_broken_manifest_under_a_workspace_is_a_broken_manifest() {
    // The audit (finding 7): a workspace that excludes `b`, and a file
    // `b/Cargo.toml` with a syntax error.
    let fake = fake(vec![
        ("Cargo.toml", ok(&metadata("/repo", &["Cargo.toml"]))),
        (
            "b/Cargo.toml",
            refused("error: failed to parse manifest at `b/Cargo.toml`\n"),
        ),
    ]);
    let workspace = |path: &str| {
        (path == "Cargo.toml")
            .then(|| "[package]\nname = \"p\"\n[workspace]\nexclude = [\"b\"]\n".to_owned())
    };
    let made = run_with(&fake, &["Cargo.toml", "b/Cargo.toml"], &workspace);
    assert!(matches!(
        made,
        Err(ReaderError::BrokenManifest { ref path, .. }) if path == "b/Cargo.toml"
    ));
}

#[test]
fn only_the_error_of_cargo_for_this_package_and_a_kept_workspace_is_an_entry() {
    let workspace = |path: &str| {
        (path == "Cargo.toml" || path == "w/Cargo.toml")
            .then(|| "[package]\nname = \"p\"\n[workspace]\n".to_owned())
    };
    let first_line = "error: current package believes it's in a workspace when it's not:";
    let cases = [
        // The words of cargo in a name, in a later line (the
        // verification of the audit fixes, item 1).
        (
            format!(
                "error: invalid character ` ` in package name: `{}`\n{}",
                "believes it's in a workspace when it's not",
                not_a_member("sub/Cargo.toml", "Cargo.toml")
            ),
            false,
        ),
        // Another package.
        (not_a_member("other/Cargo.toml", "Cargo.toml"), false),
        (not_a_member("sub/Cargo.toml", "sub/x/Cargo.toml"), false),
        (not_a_member("sub/Cargo.toml", "w/Cargo.toml"), false),
        // The first line only.
        (format!("{first_line}\n"), false),
        (not_a_member("sub/Cargo.toml", "Cargo.toml"), true),
    ];
    for (stderr, entry) in cases {
        let fake = fake(vec![
            ("Cargo.toml", ok(&metadata("/repo", &["Cargo.toml"]))),
            ("w/Cargo.toml", ok(&metadata("/repo/w", &["w/Cargo.toml"]))),
            ("sub/Cargo.toml", refused(&stderr)),
        ]);
        let made = run_with(
            &fake,
            &["Cargo.toml", "w/Cargo.toml", "sub/Cargo.toml"],
            &workspace,
        );
        match made {
            Ok((_, entries)) => assert!(entry && entries.len() == 1, "{stderr}"),
            Err(ReaderError::BrokenManifest { path, .. }) => {
                assert!(!entry && path == "sub/Cargo.toml", "{stderr}");
            }
            Err(error) => panic!("{error:?}"),
        }
    }
}

#[test]
fn an_answer_without_its_candidate_is_an_entry_and_no_workspace() {
    let answer = ok(&metadata("/repo/ab", &["ab/Cargo.toml"]));
    let fake = fake(vec![("a\u{7f}b/Cargo.toml", answer)]);
    let (kept, entries) = run(&fake, &["a\u{7f}b/Cargo.toml"]).unwrap_or_default();
    assert!(kept.is_empty());
    let place = Some(Place::file("a\u{7f}b/Cargo.toml"));
    let text = spelling::OTHER_PATH.to_owned();
    assert_eq!(entries, vec![NotLookedFor { text, place }]);
}
