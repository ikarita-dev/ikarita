use super::*;
use crate::keep::{Plan, plan};

fn apps(files: &[(&str, &str)]) -> (Vec<(String, Source)>, Vec<String>, Vec<String>) {
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(files);
    let found = find(&repo, &mut code).expect("the Apps");
    let (plan, loose) = plan(&repo, &found);
    let kept = plan
        .into_iter()
        .filter(|(_, code)| code.plan == Plan::Kept)
        .map(|(path, _)| path)
        .collect();
    (
        found
            .list
            .into_iter()
            .map(|app| (app.folder, app.source))
            .collect(),
        kept,
        loose.into_iter().collect(),
    )
}

fn list(items: &[(&str, Source)]) -> Vec<(String, Source)> {
    items.iter().map(|(f, s)| ((*f).to_owned(), *s)).collect()
}

const PROJECT: &str = "[project]\nname = \"a\"\n";
const MANAGE: &str = "import os\nos.environ.setdefault('DJANGO_SETTINGS_MODULE', 'a.settings')\n";

#[test]
fn each_step_finds_its_apps() {
    let (found, _, _) = apps(&[
        ("pyproject.toml", "[tool.uv.workspace]\n"),
        ("packages/money/pyproject.toml", PROJECT),
        (
            "packages/old/setup.py",
            "from setuptools import setup\nsetup(name='x')\n",
        ),
        ("site/requirements.txt", "flask\n"),
        ("site/deep/requirements.txt", "flask\n"),
        ("web/manage.py", MANAGE),
    ]);
    assert_eq!(
        found,
        list(&[
            ("packages/money", Source::Project),
            ("packages/old", Source::Project),
            ("site", Source::List),
            ("web", Source::Django),
        ])
    );
}

#[test]
fn a_module_with_the_name_setup_is_code() {
    let (found, kept, _) = apps(&[
        ("pyproject.toml", PROJECT),
        ("setup.py", "from setuptools import setup\nsetup()\n"),
        ("shop/setup.py", "def setup(): pass\nsetup()\n"),
    ]);
    assert_eq!(found, list(&[(".", Source::Project)]));
    assert_eq!(kept, ["shop/setup.py"]);
}

#[test]
fn a_django_project_below_a_manifest_is_the_app_of_the_manifest() {
    let one = apps(&[
        ("pyproject.toml", PROJECT),
        ("net/manage.py", MANAGE),
        ("net/a.py", ""),
    ]);
    assert_eq!(one.0, list(&[(".", Source::Project)]));
    assert_eq!(one.1, ["net/a.py"]);
    let two = apps(&[
        ("requirements.txt", ""),
        ("a/manage.py", MANAGE),
        ("b/manage.py", MANAGE),
    ]);
    assert_eq!(
        two.0,
        list(&[
            (".", Source::List),
            ("a", Source::Django),
            ("b", Source::Django)
        ])
    );
}

#[test]
fn scripts_with_no_manifest() {
    let (found, kept, loose) = apps(&[
        ("train.py", ""),
        ("data/words/prepare.py", ""),
        ("x/README.md", ""),
    ]);
    assert_eq!(found, list(&[(".", Source::Scripts)]));
    assert_eq!((kept.len(), loose.len()), (2, 0));
    let (found, _, loose) = apps(&[
        ("Cargo.toml", "[package]\n"),
        ("gen/gen.py", ""),
        (
            "api/app.py",
            "from flask import Flask\napp = Flask(__name__)\n",
        ),
        ("api/routes/a.py", ""),
        ("scripts/x.py", ""),
    ]);
    assert_eq!(found, list(&[("api", Source::Program)]));
    assert_eq!(loose, ["gen/gen.py"]);
}

#[test]
fn python_in_a_rust_repository() {
    let maturin = "[build-system]\nrequires = [\"maturin\"]\nbuild-backend = \"maturin\"\n[project]\nname = \"quick-x\"\n";
    let (found, kept, _) = apps(&[
        ("Cargo.toml", "[package]\nname = \"q\"\n"),
        ("pyproject.toml", maturin),
        ("python/quick_x/a.py", ""),
        ("crates/x/data/y.py", ""),
        ("crates/x/Cargo.toml", "[package]\n"),
        ("crates/x/cases/one/pyproject.toml", PROJECT),
        ("crates/x/cases/one/main.py", ""),
    ]);
    assert_eq!(found, list(&[(".", Source::Project)]));
    assert_eq!(kept, ["python/quick_x/a.py"]);
}

#[test]
fn a_manage_py_starts_django_also_with_its_settings_in_the_environment() {
    let manage = "import sys\nif __name__ == '__main__':\n    try:\n        from django.core.management import execute_from_command_line\n    except ImportError:\n        raise\n    execute_from_command_line(sys.argv)\n";
    let found = apps(&[("web/manage.py", manage), ("web/a.py", "")]);
    assert_eq!(found.0, list(&[("web", Source::Django)]));
    // Another framework also gives its tool this name.
    let flask = "from flask_script import Manager\nManager(app).run()\n";
    let found = apps(&[("web/manage.py", flask), ("web/a.py", "")]);
    assert_eq!(found.0, list(&[("web", Source::Scripts)]));
}
