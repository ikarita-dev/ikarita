use super::*;
use crate::{facts, run};

/// The relations of a repository: `from -> to`, `~>` for a dashed one, with
/// its line and its item.
pub(crate) fn drawn(files: &[(&str, &str)]) -> Vec<String> {
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(files);
    let run = run::run(&repo, &mut code).expect("a run");
    let facts = facts::facts(&repo, &run, &code).expect("the facts");
    let short = |name: &StableName| {
        let name = name.as_str();
        name.split_once(':')
            .map_or(name, |(_, path)| path)
            .to_owned()
    };
    facts
        .uses
        .iter()
        .map(|fact| {
            let UsesTarget::Part(to) = &fact.target else {
                panic!("a shared name")
            };
            let arrow = if fact.fact.is_exact() { "->" } else { "~>" };
            let item = fact.name.as_deref().map(|name| format!(" [{name}]"));
            format!(
                "{} {arrow} {}:{}{}",
                short(&fact.from),
                short(to),
                fact.place.line.unwrap_or(0),
                item.unwrap_or_default()
            )
        })
        .collect()
}

const LIST: (&str, &str) = ("requirements.txt", "django\n");
const MANAGE: (&str, &str) = (
    "manage.py",
    "import os\nos.environ.setdefault('DJANGO_SETTINGS_MODULE', 'site.settings')\n",
);

#[test]
fn a_quiet_package_file_draws_no_line_and_takes_none() {
    let lines = drawn(&[
        LIST,
        ("shop/__init__.py", "from .a import A\nimport json\n"),
        (
            "shop/a.py",
            "from . import b\nfrom shop import json\nA = 1\n",
        ),
        ("shop/b.py", "from .a import A\nfrom .a import A as C\n"),
        (
            "run.py",
            "from shop import A\nimport shop\nfrom run import x\n",
        ),
    ]);
    assert_eq!(
        lines,
        [
            "run.py -> shop/a.py:1",
            "run.py -> shop:2",
            "shop/a.py -> shop/b.py:1",
            "shop/b.py -> shop/a.py:1",
        ]
    );
}

#[test]
fn the_names_of_django_in_strings() {
    let settings = "INSTALLED_APPS = ['orders', 'people.apps.PeopleConfig', 'django.contrib.auth']\nAUTH_USER_MODEL = 'folk.User'\nROOT_URLCONF = 'site.urls'\nMIDDLEWARE = ['django.x.Y', 'site.mw.Tea']\n";
    let models = "from django.conf import settings\nclass Order(models.Model):\n    c = models.ForeignKey('folk.Customer')\n    u = models.ForeignKey(settings.AUTH_USER_MODEL)\n    l = models.ManyToManyField('Line')\n    g = models.ForeignKey('auth.Group')\n";
    let lines = drawn(&[
        LIST,
        MANAGE,
        ("site/settings.py", settings),
        (
            "site/urls.py",
            "urlpatterns = [path('o/', include('orders.urls'))]\n",
        ),
        ("site/mw.py", "class Tea: pass\n"),
        ("orders/models.py", models),
        ("orders/line.py", "class Line(models.Model): pass\n"),
        ("orders/urls.py", "x = get_user_model()\n"),
        (
            "people/apps.py",
            "class PeopleConfig(AppConfig):\n    name = 'people'\n    label = 'folk'\n",
        ),
        (
            "people/models/__init__.py",
            "from .customer import *\nfrom .user import User\n",
        ),
        (
            "people/models/customer.py",
            "class Customer(models.Model): pass\n",
        ),
        ("people/models/user.py", "class User(AbstractUser): pass\n"),
    ]);
    assert_eq!(
        lines,
        [
            "orders/models.py ~> orders/line.py:5 [ManyToManyField Line]",
            "orders/models.py ~> people/models/customer.py:3 [ForeignKey folk.Customer]",
            "orders/models.py ~> people/models/user.py:4 [ForeignKey settings.AUTH_USER_MODEL]",
            "orders/urls.py ~> people/models/user.py:1 [get_user_model folk.User]",
            "site/settings.py ~> site/mw.py:4 [MIDDLEWARE site.mw.Tea]",
            "site/settings.py ~> site/urls.py:3 [ROOT_URLCONF site.urls]",
            "site/urls.py ~> orders/urls.py:1 [include orders.urls]",
        ]
    );
}

#[test]
fn the_names_of_tables_in_strings() {
    let lines = drawn(&[
        ("requirements.txt", "sqlalchemy\n"),
        ("db.py", "Base = declarative_base()\n"),
        (
            "user.py",
            "from db import Base\nclass User(Base):\n    items: Mapped[list['Item']] = relationship(back_populates='u')\n    x = relationship('Missing')\n",
        ),
        (
            "item.py",
            "from db import Base\nclass Item(Base):\n    u = relationship('User')\n",
        ),
        ("schema.py", "class Item: pass\n"),
    ]);
    assert_eq!(
        lines,
        [
            "item.py -> db.py:1",
            "item.py ~> user.py:3 [relationship User]",
            "user.py -> db.py:1",
            "user.py ~> item.py:3 [type Item]",
        ]
    );
}

#[test]
fn a_package_of_the_repository_that_a_manifest_names() {
    let lines = drawn(&[
        ("money/pyproject.toml", "[project]\nname = \"money\"\n"),
        ("money/money/coin.py", "class Coin: pass\n"),
        (
            "shop/pyproject.toml",
            "[project]\nname = \"shop\"\ndependencies = [\"money\"]\n",
        ),
        ("shop/shop/a.py", "from money.coin import Coin\n"),
    ]);
    assert_eq!(
        lines,
        ["shop -> money:3", "shop/shop/a.py -> money/money/coin.py:1"]
    );
}
