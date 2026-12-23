use super::*;

fn kept(files: &[(&str, &str)]) -> Vec<String> {
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(files);
    run(&repo, &mut code)
        .expect("a run")
        .kept
        .into_iter()
        .collect()
}

const LIST: (&str, &str) = ("requirements.txt", "");

#[test]
fn an_import_brings_back_a_file_but_no_test_and_no_migration() {
    let files = [
        LIST,
        (
            "shop/a.py",
            "from tools.search import x\nfrom shop.ab_test import y\nfrom shop.test_b import z\nfrom shop.tests.c import v\nfrom shop.migrations import steps\nfrom shop.migrations import m0001\nimport shop.data_pb2\n",
        ),
        ("tools/search.py", "from tools import more\nx = 1\n"),
        ("tools/more.py", ""),
        ("tools/unused.py", ""),
        ("shop/ab_test.py", "y = 1\n"),
        ("shop/test_b.py", "z = 1\n"),
        ("shop/tests/c.py", "v = 1\n"),
        ("shop/migrations/steps.py", ""),
        ("shop/migrations/0001_initial.py", ""),
        ("shop/data_pb2.py", ""),
    ];
    assert_eq!(
        kept(&files),
        [
            "shop/a.py",
            "shop/ab_test.py",
            "shop/migrations/steps.py",
            "tools/more.py",
            "tools/search.py",
        ]
    );
}

#[test]
fn installed_apps_brings_back_a_folder() {
    let files = [
        LIST,
        (
            "site/settings.py",
            "INSTALLED_APPS = ['docs', 'examples.shop.apps.ShopConfig']\n",
        ),
        ("docs/models.py", ""),
        ("docs/tests/a.py", ""),
        ("docs/migrations/0001_initial.py", ""),
        ("examples/shop/apps.py", ""),
        ("examples/other/a.py", ""),
    ];
    assert_eq!(
        kept(&files),
        [
            "docs/models.py",
            "examples/shop/apps.py",
            "site/settings.py"
        ]
    );
}

#[test]
fn a_project_with_no_code_is_no_app() {
    let files = [
        ("pyproject.toml", "[project]\nname = \"root\"\n"),
        ("a/pyproject.toml", "[project]\nname = \"a\"\n"),
        ("a/x.py", "x = 1\n"),
        ("b/pyproject.toml", "[project]\nname = \"b\"\n"),
        ("b/b/__init__.py", ""),
    ];
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let run = run(&repo, &mut PyFiles::in_memory(&files)).expect("a run");
    let folders: Vec<&str> = run
        .apps
        .list
        .iter()
        .map(|app| app.folder.as_str())
        .collect();
    assert_eq!(folders, ["a"]);
}

#[test]
fn a_generated_file_is_left_out() {
    let files = [
        LIST,
        ("a.py", "import b\n"),
        ("b.py", "# @generated\nx = 1\n"),
    ];
    assert_eq!(kept(&files), ["a.py"]);
}
