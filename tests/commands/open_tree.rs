//! The list "Parts" in the snapshot of `open --out` (12d, 14a "The list
//! Parts"; D750 to D757): the rows are the names that git gives, a hidden
//! file and a link are in it, a file that git ignores or that is in no
//! commit is not, and the changed files have their sign.

use std::fs;

use serde_json::Value;

use super::harness::TestRepo;

/// The snapshot inside a page (12a, "The data inside the page").
fn snapshot_of(repo: &TestRepo, args: &[&str]) -> Value {
    let ran = repo.run(&[&["open", "--out", "../tmp/map.html"], args].concat());
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let start =
        page.find("id=\"ikarita-data\">").expect("the data block") + "id=\"ikarita-data\">".len();
    let end = start + page[start..].find("</script>").expect("its end");
    serde_json::from_str(&page[start..end]).expect("the snapshot")
}

/// Each file of the rows: its sign, its path and its reason.
fn files(tree: &Value) -> Vec<(String, String, String)> {
    fn walk(tree: &Value, rows: &[Value], above: &str, out: &mut Vec<(String, String, String)>) {
        for row in rows {
            if let Some(text) = row.as_str() {
                let (mark, name) = text.split_once('/').unwrap_or(("", text));
                let digits = mark.trim_end_matches(|c: char| !c.is_ascii_digit());
                let word = digits
                    .parse::<usize>()
                    .map_or("", |at| tree["words"][at].as_str().expect("a word"));
                out.push((
                    mark[digits.len()..].to_owned(),
                    format!("{above}{name}"),
                    word.to_owned(),
                ));
            } else if let Some(items) = row.as_array() {
                let text = items[0].as_str().expect("a name").trim_end_matches('/');
                let name = text.rsplit('/').next().expect("a name");
                walk(tree, &items[1..], &format!("{above}{name}/"), out);
            }
        }
    }
    let mut out = Vec::new();
    walk(tree, tree["rows"].as_array().expect("rows"), "", &mut out);
    out
}

#[test]
fn the_list_has_the_names_of_git_and_no_name_that_is_in_no_commit() {
    let repo = TestRepo::with_example("example-shop");
    repo.write(".github/workflows/checks.yml", "on: push\n");
    repo.write(".env", "SECRET=1\n");
    repo.write(".gitignore", "*.log\n");
    repo.write("old.md", "old\n");
    repo.commit_all();
    repo.write("ignored.log", "x\n");
    repo.write("draft/salary.md", "x\n");
    repo.write("staged.md", "x\n");
    repo.git(&["add", "staged.md"]);
    repo.write("Cargo.toml", &format!("{}# x\n", repo.read("Cargo.toml")));
    fs::remove_file(repo.root.join("old.md")).expect("the file");
    #[cfg(unix)]
    std::os::unix::fs::symlink("Cargo.toml", repo.root.join("draft-link")).expect("a link");
    let tree = snapshot_of(&repo, &["--since", "HEAD"])["tree"].take();
    let found = files(&tree);
    let mut names: Vec<&str> = found.iter().map(|(_, path, _)| path.as_str()).collect();
    names.sort_unstable();
    let listed = repo.git(&["ls-tree", "-r", "-z", "--name-only", "HEAD"]);
    let mut expected: Vec<&str> = listed.split('\0').filter(|path| !path.is_empty()).collect();
    expected.sort_unstable();
    assert_eq!(names, expected);
    let of = |path: &str| {
        let row = found
            .iter()
            .find(|(_, name, _)| name == path)
            .expect("a row");
        (row.0.as_str(), row.2.as_str())
    };
    assert_eq!(of("Cargo.toml"), ("~", "settings"));
    assert_eq!(of("old.md"), ("-", ""));
    assert_eq!(of(".github/workflows/checks.yml"), ("", "CI"));
    assert_eq!(of(".gitignore"), ("", "settings of git"));
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    for name in ["SECRET", "salary", "staged.md", "ignored.log", "draft"] {
        assert!(!page.contains(name), "the page holds {name}");
    }
}

/// The path of each folder whose row has a part, with the name of the part.
fn folder_parts(snapshot: &Value) -> Vec<(String, String)> {
    fn walk(all: &Value, row: &Value, above: &str, out: &mut Vec<(String, String)>) {
        let Some(items) = row.as_array() else { return };
        let text = items[0].as_str().expect("a name").trim_end_matches('/');
        let path = format!("{above}{}", text.rsplit('/').next().expect("a name"));
        if let Some(at) = items.get(1).and_then(Value::as_u64) {
            let at = usize::try_from(at).expect("a position");
            let name = all["now"]["parts"][at]["name"].as_str().expect("a part");
            out.push((path.clone(), name.to_owned()));
        }
        for item in &items[1..] {
            walk(all, item, &format!("{path}/"), out);
        }
    }
    let mut out = Vec::new();
    for row in snapshot["tree"]["rows"].as_array().expect("rows") {
        walk(snapshot, row, "", &mut out);
    }
    out
}

/// A folder that Rust or Go code reads or serves is on its own row, between
/// the other folders of `src/`, and not at the end (28a, D753).
#[test]
fn a_content_folder_and_a_static_folder_of_rust_and_go_are_at_their_place() {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"desk\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("src/api/mod.rs", "//! The API.\n");
    repo.write("src/zone/mod.rs", "//! The zone.\n");
    repo.write(
        "src/main.rs",
        "mod api;\nmod zone;\n\nconst PAGE: &str = include_str!(\"static/page.json\");\n\nfn main() {\n    println!(\"{PAGE}\");\n}\n",
    );
    repo.write("src/static/page.json", "{}\n");
    repo.write("tool/go.mod", "module example.com/tool\n\ngo 1.21\n");
    repo.write(
        "tool/main.go",
        "package main\n\nimport (\n\t\"embed\"\n\t\"net/http\"\n)\n\n//go:embed static\nvar files embed.FS\n\nfunc main() {\n\thttp.Handle(\"/\", http.FileServer(http.FS(files)))\n}\n",
    );
    repo.write("tool/static/a.css", "a {}\n");
    repo.write("tool/zone/zone.go", "package zone\n");
    repo.commit_all();
    let found = folder_parts(&snapshot_of(&repo, &[]));
    let of = |path: &str| {
        found
            .iter()
            .find(|(row, _)| row == path)
            .map(|(_, part)| part)
    };
    let rows: Vec<&str> = found.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        rows,
        [
            "src",
            "src/api",
            "src/static",
            "src/zone",
            "tool",
            "tool/static",
            "tool/zone"
        ],
    );
    assert_eq!(
        of("src/static").expect("a part"),
        "content-folder:src/static"
    );
    assert_eq!(
        of("tool/static").expect("a part"),
        "static-folder:tool/static"
    );
}
