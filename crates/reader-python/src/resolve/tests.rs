use super::*;
use crate::paths::Repo;
use crate::{apps, run};

/// The files that each import of `from` reaches, with `~` for one that is
/// not exact and `?` for one that the repository does not hold.
fn reached(files: &[(&str, &str)], from: &str) -> Vec<String> {
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = apps::PyFiles::in_memory(files);
    let run = run::run(&repo, &mut code).expect("a run");
    let modules = Modules::new(&repo, &run.apps, run::packages(&run.apps));
    let search = Search::new(&modules, &code);
    let app = run.apps.owner(from).expect("an App");
    let file = code.code(from).expect("a file");
    file.imports
        .iter()
        .flat_map(|import| {
            let found = search.import(app, from, import);
            let mut out: Vec<String> = found
                .files
                .into_iter()
                .map(|r| {
                    if r.exact {
                        r.path
                    } else {
                        format!("~{}", r.path)
                    }
                })
                .collect();
            if found.missing {
                out.push(format!("?{}", import.module));
            }
            out
        })
        .collect()
}

const PROJECT: (&str, &str) = ("pyproject.toml", "[project]\nname = \"shop\"\n");

#[test]
fn a_dotted_name_is_a_file_or_a_package() {
    let files = [
        PROJECT,
        ("shop/__init__.py", ""),
        (
            "shop/a.py",
            "import shop.b\nimport shop.c.d\nfrom shop import b, c\nfrom shop.c import d, X\nimport os\nimport shop.none\n",
        ),
        ("shop/b.py", "x = 1\n"),
        ("shop/c/__init__.py", "X = 1\n"),
        ("shop/c/d.py", "y = 1\n"),
        ("shop/c.py", "z = 1\n"),
    ];
    assert_eq!(
        reached(&files, "shop/a.py"),
        [
            "shop/b.py",
            "shop/c/d.py",
            "shop/b.py",
            "shop/c/__init__.py",
            "shop/c/d.py",
            "shop/c/__init__.py",
            "?shop.none",
        ]
    );
}

#[test]
fn a_relative_name_starts_at_the_package_of_the_file() {
    let files = [
        PROJECT,
        ("shop/__init__.py", "db = 1\n"),
        ("shop/views.py", "x = 1\n"),
        ("shop/deep/__init__.py", ""),
        (
            "shop/deep/a.py",
            "from . import b\nfrom .b import Y\nfrom .. import views, db\nfrom ..views import x\nfrom .... import z\nfrom ._version import v\n",
        ),
        ("shop/deep/b.py", "Y = 1\n"),
    ];
    assert_eq!(
        reached(&files, "shop/deep/a.py"),
        [
            "shop/deep/b.py",
            "shop/deep/b.py",
            "shop/views.py",
            "shop/__init__.py",
            "shop/views.py",
            "?",
            "?_version",
        ]
    );
}

#[test]
fn a_name_goes_to_the_file_that_defines_it() {
    let files = [
        PROJECT,
        (
            "run.py",
            "from shop import Client, Order, helper, json, none, _hidden, Money, cfg\n",
        ),
        (
            "shop/__init__.py",
            "from .client import Client\nfrom .models import *\nfrom .tools import helper as helper\nfrom shop import settings as cfg\nimport json\n",
        ),
        ("shop/client.py", "class Client: pass\n"),
        (
            "shop/models/__init__.py",
            "from .order import *\nfrom .money import Money\n",
        ),
        (
            "shop/models/order.py",
            "__all__ = ['Order']\nclass Order: pass\ndef none(): pass\n_hidden = 1\n",
        ),
        ("shop/models/money.py", "from .money import Money\n"),
        ("shop/tools.py", "def helper(): pass\n"),
        ("shop/settings.py", "A = 1\n"),
    ];
    assert_eq!(
        reached(&files, "run.py"),
        [
            "shop/client.py",
            "shop/models/order.py",
            "shop/tools.py",
            // `json`, `none` and `_hidden` stay at the package.
            "shop/__init__.py",
            "shop/models/money.py",
            "shop/settings.py",
        ]
    );
}

#[test]
fn the_roots_of_an_app() {
    let src = [
        PROJECT,
        ("src/shop/__init__.py", ""),
        ("src/shop/a.py", "x = 1\n"),
        ("run.py", "from shop.a import x\n"),
    ];
    assert_eq!(reached(&src, "run.py"), ["src/shop/a.py"]);
    let below = [
        PROJECT,
        ("backend/shop/a.py", "from shop.b import x\n"),
        ("backend/shop/b.py", "x = 1\n"),
    ];
    assert_eq!(reached(&below, "backend/shop/a.py"), ["backend/shop/b.py"]);
    let manage = "import os\nos.environ.setdefault('DJANGO_SETTINGS_MODULE', 'a.settings')\n";
    let django = [
        PROJECT,
        ("net/manage.py", manage),
        ("net/a/x.py", "from b.y import z\n"),
        ("net/b/y.py", "z = 1\n"),
    ];
    assert_eq!(reached(&django, "net/a/x.py"), ["net/b/y.py"]);
    let script = [
        ("train.py", "import model\n"),
        ("model.py", ""),
        ("data/words/prepare.py", "import clean\nimport model\n"),
        ("data/words/clean.py", ""),
    ];
    assert_eq!(reached(&script, "train.py"), ["model.py"]);
    assert_eq!(
        reached(&script, "data/words/prepare.py"),
        ["~data/words/clean.py", "model.py"]
    );
}

#[test]
fn an_app_reaches_the_packages_that_it_names() {
    let tax = "[project]\nname = \"acme-tax\"\ndependencies = [\"acme.money>=1\"]\n";
    let money = "[project]\nname = \"acme_money\"\n";
    let files = [
        ("packages/tax/pyproject.toml", tax),
        (
            "packages/tax/src/acme/tax/a.py",
            "from acme.money.coin import Coin\nfrom acme.tax import b\n",
        ),
        ("packages/tax/src/acme/tax/b.py", "x = 1\n"),
        ("packages/money/pyproject.toml", money),
        (
            "packages/money/src/acme/money/coin.py",
            "class Coin: pass\n",
        ),
    ];
    assert_eq!(
        reached(&files, "packages/tax/src/acme/tax/a.py"),
        [
            "packages/money/src/acme/money/coin.py",
            "packages/tax/src/acme/tax/b.py",
        ]
    );
}

#[test]
fn an_import_names_a_package_that_the_manifest_does_not() {
    let files = [
        ("a/pyproject.toml", "[project]\nname = \"chat\"\n"),
        (
            "a/chat/x.py",
            "from chat_openai import Model\nfrom other import y\n",
        ),
        ("b/pyproject.toml", "[project]\nname = \"chat-openai\"\n"),
        ("b/chat_openai/__init__.py", "from .m import Model\n"),
        ("b/chat_openai/m.py", "class Model: pass\n"),
        ("c/pyproject.toml", "[project]\nname = \"third\"\n"),
        ("c/other.py", "y = 1\n"),
    ];
    assert_eq!(reached(&files, "a/chat/x.py"), ["b/chat_openai/m.py"]);
}

#[test]
fn a_compiled_module_with_a_stub_is_not_missing() {
    let files = [
        PROJECT,
        ("shop/__init__.py", ""),
        (
            "shop/a.py",
            "from shop._fast import x\nfrom ._fast import y\n",
        ),
        ("shop/_fast.pyi", ""),
    ];
    assert_eq!(reached(&files, "shop/a.py"), Vec::<String>::new());
}
