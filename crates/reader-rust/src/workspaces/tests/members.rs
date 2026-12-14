//! The error of cargo for a package that its workspace does not include
//! (04a, step 5.2): only the fixed text that names this package and a
//! kept workspace above it (the verification of the audit fixes, item 1).

use super::*;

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
