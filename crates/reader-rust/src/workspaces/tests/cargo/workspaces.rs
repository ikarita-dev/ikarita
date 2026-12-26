//! The members of a workspace, their order and the links, against `cargo`.

use super::*;

/// The files of the packages at these folders, and the root manifest.
fn packages(root: &str, own: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut files = vec![("Cargo.toml".to_owned(), root.to_owned())];
    for (folder, more) in own {
        let name = folder.rsplit('/').next().unwrap_or(folder);
        files.push((format!("{folder}/Cargo.toml"), package(name, more)));
        files.push((format!("{folder}/src/lib.rs"), String::new()));
    }
    files
}

#[test]
fn the_members_of_a_workspace_and_their_order() {
    let with_root = package(
        "r",
        "[workspace]\nmembers = [\"z\", \"b\"]\n[dependencies]\nm = { path = \"m\" }\n",
    );
    type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], usize);
    let cases: [Case<'_>; 7] = [
        (&with_root, &[("z", ""), ("b", ""), ("m", "")], 3),
        (
            "[workspace]\nmembers = [\"c/*\", \"./x/\", \"y/../y\"]\nexclude = [\"c/a\"]\n",
            &[
                ("c/a", ""),
                ("c/b", "[dependencies]\na = { path = \"../a\" }\n"),
                ("x", ""),
                ("y", ""),
            ],
            4,
        ),
        // The path dependency of a test is a member too.
        (
            "[workspace]\nmembers = [\"a\"]\n",
            &[
                ("a", "[dev-dependencies]\nd = { path = \"../d\" }\n"),
                ("d", ""),
            ],
            2,
        ),
        (
            "[workspace]\nmembers = [\"a\"]\nexclude = [\"a\"]\n",
            &[("a", "")],
            1,
        ),
        // A package below an excluded folder looks for a root above it.
        (
            "[workspace]\nmembers = [\"m/x\"]\n[workspace.package]\n",
            &[("m/x", "")],
            1,
        ),
        (
            "[workspace]\nmembers = [\"c/[a-b]?\"]\n",
            &[("c/a1", ""), ("c/b1", ""), ("c/c1", "")],
            2,
        ),
        (
            "[workspace]\nmembers = [\"a\"]\n",
            &[("a", ""), ("b", "[workspace]\n")],
            2,
        ),
    ];
    for (root, own, count) in cases {
        let mut files = packages(root, own);
        if root.contains("name = \"r\"") {
            files.push(("src/lib.rs".to_owned(), String::new()));
        }
        let files: Vec<(&str, &str)> = files
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        same(&files, count + usize::from(root.contains("name = \"r\"")));
    }
}

#[test]
fn a_workspace_in_another_folder() {
    let own = |more: &str| package("p", more).replace("edition", "workspace = \"w\"\nedition");
    let dependency = "[dependencies]\np = { path = \"../..\" }\n";
    let files = [
        ("Cargo.toml", own("").as_str()),
        ("src/lib.rs", ""),
        ("w/Cargo.toml", "[workspace]\nmembers = [\"a\"]\n"),
        ("w/a/Cargo.toml", &package("a", dependency)),
        ("w/a/src/lib.rs", ""),
    ]
    .map(|(path, text)| (path, text.to_owned()));
    let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (*a, b.as_str())).collect();
    same(&files, 2);
}

#[test]
fn a_symbolic_link_to_a_file_or_a_folder() {
    let folder = Folder::new(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        ("real/Cargo.toml", &package("real", "")),
        ("shared/lib.rs", ""),
        ("shared/bin/tool.rs", MAIN),
        ("crates/a/Cargo.toml", &package("a", "")),
    ]);
    for (to, link) in [
        ("../real", "crates/real"),
        ("../../shared", "crates/a/src"),
        ("../shared", "real/src"),
    ] {
        std::os::unix::fs::symlink(to, folder.0.join(link)).expect("a link");
    }
    let (different, count) = differences(&folder.0);
    assert!(different.is_empty(), "{}", different.join("\n"));
    assert_eq!(count, 2);
}
