//! The reader against `cargo metadata`: for a manifest that `cargo` accepts,
//! both give the same packages. `cargo` is a tool of these tests only.

use std::collections::BTreeMap;
use std::process::Command;

use serde_json::Value;

use super::*;

/// A package in one line of text, the same for `cargo` and for the reader.
fn line_of(package: &Package) -> String {
    let mut targets: Vec<String> = package
        .targets
        .iter()
        .map(|target| {
            format!(
                "{:?} {} {} {}",
                target.kind,
                if target.kind == Kind::Other {
                    ""
                } else {
                    &target.name
                },
                target.root.as_deref().unwrap_or("outside"),
                target.edition_2015
            )
        })
        .collect();
    targets.sort();
    let dependencies: Vec<String> = package
        .dependencies
        .iter()
        .map(|own| {
            format!(
                "{} {} {:?} {:?} {} {:?}",
                own.name, own.normal, own.rename, own.folder, own.req, own.features
            )
        })
        .collect();
    format!(
        "{} {:?}\n  {}\n  {}",
        package.name,
        package.description,
        targets.join("\n  "),
        dependencies.join("\n  ")
    )
}

/// The root of the workspace and the packages in their order, from `cargo`;
/// `None` when it refuses the manifest.
fn by_cargo(root: &Path, manifest: &str) -> Option<(String, Vec<Package>)> {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .arg("--manifest-path")
        .arg(root.join(manifest))
        .current_dir("/")
        .output()
        .expect("cargo");
    if !output.status.success() {
        return None;
    }
    let real = root.canonicalize().expect("the root");
    let inside = |path: &Value| {
        let path = Path::new(path.as_str()?);
        let resolved = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let rest = resolved
            .strip_prefix(&real)
            .or_else(|_| resolved.strip_prefix(root));
        Some(rest.ok()?.to_str()?.to_owned())
    };
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let texts = |value: &Value| -> Vec<String> {
        value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(text)
            .collect()
    };
    let json: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let packages = list(&json["packages"])
        .iter()
        .map(|package| Package {
            name: text(&package["name"]).expect("a name"),
            manifest: inside(&package["manifest_path"]).unwrap_or_default(),
            description: text(&package["description"]),
            targets: list(&package["targets"])
                .iter()
                .map(|target| {
                    let kinds = texts(&target["kind"]);
                    let is =
                        |names: &[&str]| kinds.iter().any(|kind| names.contains(&kind.as_str()));
                    Target {
                        kind: if is(&["bin"]) {
                            Kind::Binary
                        } else if is(&["example", "test", "bench", "custom-build"]) {
                            Kind::Other
                        } else {
                            let cdylib = texts(&target["crate_types"]).contains(&"cdylib".into());
                            Kind::Library { cdylib }
                        },
                        name: text(&target["name"]).expect("a name"),
                        root: inside(&target["src_path"]),
                        edition_2015: target["edition"] == "2015",
                    }
                })
                .collect(),
            dependencies: list(&package["dependencies"])
                .iter()
                .map(|own| Dependency {
                    name: text(&own["name"]).expect("a name"),
                    normal: own["kind"].is_null(),
                    rename: text(&own["rename"]),
                    folder: inside(&own["path"]),
                    missing: None,
                    req: text(&own["req"]).unwrap_or_default(),
                    features: texts(&own["features"]),
                })
                .collect(),
        })
        .collect();
    Some((inside(&json["workspace_root"])?, packages))
}

/// The differences between the reader and `cargo`, and the number of the
/// packages of both.
fn differences(root: &Path) -> (Vec<String>, usize) {
    let found = found(root);
    let mut different = Vec::new();
    let mut count = 0;
    let candidates: BTreeMap<&str, (&str, &Package)> = found
        .workspaces
        .iter()
        .flat_map(|own| {
            own.packages
                .iter()
                .map(|package| (own.root.as_str(), package))
        })
        .map(|(root, package)| (package.manifest.as_str(), (root, package)))
        .collect();
    for workspace in &found.workspaces {
        let manifest = join(&workspace.root, "Cargo.toml");
        let Some((folder, packages)) = by_cargo(root, &manifest) else {
            continue;
        };
        if folder != workspace.root {
            different.push(format!("{manifest}: cargo has the workspace {folder}"));
        }
        // A package in a folder that is no candidate gives no part.
        let expected: Vec<&Package> = packages
            .iter()
            .filter(|package| {
                let listed = std::slice::from_ref(&package.manifest);
                !crate::candidates::candidates(listed).is_empty()
            })
            .collect();
        let names = |own: &Package| own.manifest.clone();
        let own: Vec<String> = workspace.packages.iter().map(names).collect();
        let of_cargo: Vec<String> = expected.iter().map(|own| names(own)).collect();
        if own != of_cargo {
            different.push(format!("{manifest}: {own:?} and not {of_cargo:?}"));
        }
        for package in expected {
            count += 1;
            let Some((_, own)) = candidates.get(package.manifest.as_str()) else {
                continue;
            };
            let (own, of_cargo) = (line_of(own), line_of(package));
            if own != of_cargo {
                different.push(format!(
                    "{}\nREADER {own}\nCARGO  {of_cargo}",
                    package.manifest
                ));
            }
        }
    }
    (different, count)
}

const MAIN: &str = "fn main() {}\n";

/// The files of a case with one package `p`, and the sources that it has.
fn one<'a>(manifest: &'a str, sources: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    let sources = sources.iter().map(|path| (*path, MAIN));
    sources.chain([("Cargo.toml", manifest)]).collect()
}

/// Each package of the case is the same for `cargo`, which accepts it.
fn same(files: &[(&str, &str)], packages: usize) {
    let folder = Folder::new(files);
    let (different, count) = differences(&folder.0);
    assert!(different.is_empty(), "{}", different.join("\n"));
    assert_eq!(count, packages, "cargo refuses a manifest of {files:?}");
}

#[test]
fn the_targets_of_a_package() {
    let sources = [
        "src/lib.rs",
        "src/main.rs",
        "src/bin/a.rs",
        "src/bin/b/main.rs",
        "src/bin/b/other.rs",
        "examples/e.rs",
        "tests/t/main.rs",
        "benches/b.rs",
        "build.rs",
    ];
    for more in [
        "",
        "autobins = false\nautolib = false\nautoexamples = false\n",
        "build = false\n[lib]\nname = \"other\"\ncrate-type = [\"cdylib\", \"rlib\"]\n",
        "[lib]\nproc-macro = true\n",
        "[lib]\nedition = \"2015\"\ncrate_type = [\"cdylib\"]\n",
        "[[bin]]\nname = \"x\"\npath = \"src/bin/a.rs\"\n",
        "[[bin]]\nname = \"a\"\n[[bin]]\nname = \"gone\"\npath = \"src/gone.rs\"\n",
        "autobins = false\n[[bin]]\nname = \"b\"\n",
    ] {
        same(&one(&package("p-q", more), &sources), 1);
    }
}

#[test]
fn the_targets_of_the_edition_2015() {
    let old = |more: &str| package("p", more).replace("edition = \"2021\"\n", "");
    same(&one(&old(""), &["src/main.rs", "src/bin/a.rs"]), 1);
    same(
        &one(
            &old("[[bin]]\nname = \"x\"\n"),
            &["src/main.rs", "src/bin/y.rs"],
        ),
        1,
    );
    same(&one(&old("[[bin]]\nname = \"z\"\n"), &["src/z.rs"]), 1);
    same(
        &one(&old("[[bin]]\nname = \"m\"\n"), &["src/bin/main.rs"]),
        1,
    );
    same(&one(&old("[lib]\n"), &["src/p.rs"]), 1);
    let bins = old("[[bin]]\nname = \"x\"\npath = \"src/main.rs\"\n");
    same(
        &one(&bins, &["src/lib.rs", "src/main.rs", "src/bin/y.rs"]),
        1,
    );
}

#[test]
fn the_dependencies_of_a_package() {
    let manifest = package(
        "p",
        r#"
[dependencies]
serde = { package = "serde", version = "1.x" }
z = { version = " >= 1.2 , <2.0.0+b", features = ["b", "a"] }
q = "1.*"
w = "~1.2"
v = "1.2.3-rc.1+x"
any = { git = "https://example.com/any" }
[target.'cfg(windows)'.dependencies]
w = "1"
[target.'cfg(unix)'.dependencies]
a = "1"
[target.'cfg(unix)'.dev-dependencies]
c = "=1"
[build_dependencies]
bb = "1"
[dev-dependencies]
dd = "1"
"#,
    );
    same(&one(&manifest, &["src/lib.rs"]), 1);
}

#[test]
fn the_values_that_a_member_takes_from_its_workspace() {
    let root = r#"
[workspace]
members = ["a"]
[workspace.package]
description = " The text. "
edition = "2018"
[workspace.dependencies]
k = { package = "kk", path = "a/../k", version = "2", features = ["f"] }
"#;
    let member = r#"
[package]
name = "a"
version = "0.1.0"
description.workspace = true
edition.workspace = true
[dependencies]
k = { workspace = true, features = ["g", "f"] }
"#;
    let files = [
        ("Cargo.toml", root),
        ("a/Cargo.toml", member),
        ("a/src/lib.rs", ""),
        ("k/Cargo.toml", &package("kk", "")),
        ("k/src/lib.rs", ""),
    ];
    same(&files, 2);
}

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

/// By hand, for the packages of a folder of repositories:
/// `REPOSITORIES=<folder> cargo test -p <this crate> -- --ignored of_a_folder`.
#[test]
#[ignore = "needs a folder of repositories"]
fn the_packages_of_a_folder_of_repositories() {
    let Some(folder) = std::env::var_os("REPOSITORIES") else {
        return;
    };
    let mut total = 0;
    let mut all = Vec::new();
    for entry in std::fs::read_dir(folder).expect("the folder").flatten() {
        let (different, count) = differences(&entry.path());
        total += count;
        all.extend(
            different
                .iter()
                .map(|text| format!("{:?}: {text}", entry.file_name())),
        );
    }
    assert!(
        all.is_empty(),
        "{} of {total}\n{}",
        all.len(),
        all.join("\n")
    );
    eprintln!("{total} packages are the same");
}
