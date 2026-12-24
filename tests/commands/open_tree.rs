//! The list "Parts" in the snapshot of `open --out` (12d, 14a "The list
//! Parts"; D750 to D757): the rows are the names that git gives, a hidden
//! file and a link are in it, a file that git ignores or that is in no
//! commit is not, and the changed files have their sign.

use std::fs;

use serde_json::Value;

use super::harness::TestRepo;

/// The snapshot inside a page (12a, "The data inside the page").
fn tree_of(repo: &TestRepo, args: &[&str]) -> Value {
    let ran = repo.run(&[&["open", "--out", "../tmp/map.html"], args].concat());
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let start =
        page.find("id=\"ikarita-data\">").expect("the data block") + "id=\"ikarita-data\">".len();
    let end = start + page[start..].find("</script>").expect("its end");
    let mut snapshot: Value = serde_json::from_str(&page[start..end]).expect("the snapshot");
    snapshot["tree"].take()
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
    repo.write(".github/workflows/ci.yml", "on: push\n");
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
    let tree = tree_of(&repo, &["--since", "HEAD"]);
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
    assert_eq!(of(".github/workflows/ci.yml"), ("", "CI"));
    assert_eq!(of(".gitignore"), ("", "settings of git"));
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    for name in ["SECRET", "salary", "staged.md", "ignored.log", "draft"] {
        assert!(!page.contains(name), "the page holds {name}");
    }
}
