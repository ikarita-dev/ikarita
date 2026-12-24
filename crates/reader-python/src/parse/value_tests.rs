use super::tests::read;
use super::{How, RefKind};

fn engines(text: &str) -> Vec<(String, How)> {
    read(text)
        .engines
        .into_iter()
        .map(|word| (word.engine, word.how))
        .collect()
}

fn one(engine: &str, how: How) -> Vec<(String, How)> {
    vec![(engine.to_owned(), how)]
}

#[test]
fn the_engine_of_a_database() {
    let postgres = |how| one("postgresql", how);
    assert_eq!(
        engines(
            "DATABASES = {'default': {'ENGINE': 'django.db.backends.postgresql', 'PASSWORD': 'x'}}\n"
        ),
        postgres(How::Django)
    );
    assert_eq!(
        engines(
            "if os.getenv('DB') == 'my':\n    DATABASES = {'default': {'ENGINE': 'django.db.backends.mysql'}}\n"
        ),
        one("mysql", How::DjangoChoice)
    );
    assert_eq!(
        engines(
            "DATABASES = {'default': {'ENGINE': os.getenv('E', 'django.db.backends.sqlite3')}}\n"
        ),
        one("sqlite", How::DjangoChoice)
    );
    assert_eq!(
        engines("DATABASES = {'default': dj_database_url.config(default='postgres://u:p@h/d')}\n"),
        postgres(How::Default)
    );
    assert_eq!(
        engines("engine = create_engine(f'postgresql+psycopg://{user}@h/d')\n"),
        postgres(How::Address)
    );
    assert_eq!(
        engines("app.config['SQLALCHEMY_DATABASE_URI'] = os.getenv('X') or 'sqlite:///' + path\n"),
        one("sqlite", How::Default)
    );
    assert_eq!(
        engines(
            "from pydantic_settings import BaseSettings\nclass S(BaseSettings):\n    DATABASE_URL: PostgresDsn\n"
        ),
        postgres(How::Address)
    );
    assert_eq!(engines("x = 'postgresql://u:p@h/d'\n"), []);
    assert_eq!(engines("url.replace('postgres://', 'postgresql://')\n"), []);
}

fn env(text: &str) -> Vec<Option<String>> {
    read(text).env.into_iter().map(|read| read.name).collect()
}

#[test]
fn the_variables() {
    let some = |list: &[&str]| {
        list.iter()
            .map(|n| Some((*n).to_owned()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        env("import os\nos.environ['A']\nos.environ.get('B')\nos.getenv('C', 'x')\n"),
        some(&["A", "B", "C"])
    );
    assert_eq!(
        env("from os import environ, getenv\nenviron['A']\ngetenv('B')\n"),
        some(&["A", "B"])
    );
    assert_eq!(env("import os\nos.getenv(name)\n"), [None]);
    assert_eq!(
        env("env = environ.Env()\nenv('A')\nenv.bool('B')\nenv(name)\n"),
        some(&["A", "B"])
    );
    assert_eq!(
        env("from decouple import config\nconfig('A', default=1)\n"),
        some(&["A"])
    );
    assert_eq!(
        env(
            "class S(BaseSettings):\n    model_config = SettingsConfigDict(env_prefix='SHOP_')\n    api_key: str\n    url: str = Field(alias='OTHER')\n    x = 1\n    KINDS: ClassVar[int] = 1\n"
        ),
        some(&["SHOP_API_KEY", "OTHER"])
    );
}

#[test]
fn the_names_in_strings() {
    let refs = |text: &str| {
        read(text)
            .refs
            .into_iter()
            .map(|found| (found.kind, found.name, found.by))
            .collect::<Vec<_>>()
    };
    let one = |kind, name: &str, by: &str| vec![(kind, name.to_owned(), by.to_owned())];
    assert_eq!(
        refs("c = models.ForeignKey('customers.Customer', on_delete=x)\n"),
        one(RefKind::Model, "customers.Customer", "ForeignKey")
    );
    assert_eq!(refs("c = ForeignKey('users.id')\n"), []);
    assert_eq!(refs("c = models.ForeignKey(to='self')\n"), []);
    assert_eq!(
        refs("from django.conf import settings\nc = models.ForeignKey(settings.AUTH_USER_MODEL)\n"),
        one(RefKind::User, "settings.AUTH_USER_MODEL", "ForeignKey")
    );
    assert_eq!(
        refs("path('o/', include('orders.urls'))\n"),
        one(RefKind::Module, "orders.urls", "include")
    );
    assert_eq!(
        refs("apps.get_model('a', 'B')\n"),
        one(RefKind::Model, "a.B", "get_model")
    );
    assert_eq!(
        refs("items = relationship('Item')\n"),
        one(RefKind::Table, "Item", "relationship")
    );
    assert_eq!(
        refs("class A(Base):\n    b: Mapped[list['Item']] = relationship()\n"),
        one(RefKind::Table, "Item", "type")
    );
}

#[test]
fn the_paths_and_the_served_folders() {
    let served = |text: &str| {
        read(text)
            .served
            .into_iter()
            .map(|s| (s.path.from_file, s.path.path, s.at))
            .collect::<Vec<_>>()
    };
    let one = |file, path: &str, at: &str| vec![(file, path.to_owned(), at.to_owned())];
    let mount = "from starlette.staticfiles import StaticFiles\nfrom pathlib import Path\n";
    assert_eq!(
        served(&format!(
            "{mount}app.mount('/s', StaticFiles(directory='web/static'))\n"
        )),
        one(false, "web/static", "/s")
    );
    assert_eq!(
        served(&format!(
            "{mount}B = Path(__file__).resolve().parent\napp.mount('/s', StaticFiles(directory=B / 'static'))\n"
        )),
        one(true, "static", "/s")
    );
    assert_eq!(
        served("from flask import Flask\napp = Flask(__name__)\n"),
        one(true, "static", "/static")
    );
    assert_eq!(
        served(
            "from flask import Blueprint\nb = Blueprint('a', __name__, static_folder='files', url_prefix='/a')\n"
        ),
        one(true, "files", "/a/files")
    );
    let dirs = |text: &str| {
        read(text)
            .settings
            .remove(0)
            .paths
            .into_iter()
            .map(|p| (p.from_file, p.path))
            .collect::<Vec<_>>()
    };
    let base = "import os\nfrom pathlib import Path\nBASE = Path(__file__).resolve().parent.parent\nD = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))\n";
    assert_eq!(
        dirs(&format!(
            "{base}STATICFILES_DIRS = [BASE / 'static', os.path.join(D, 'a', 'b'), ('x', Path(__file__).parents[1] / 'c')]\n"
        )),
        [
            (true, "../static".to_owned()),
            (true, "../a/b".to_owned()),
            (true, "../c".to_owned())
        ]
    );
}

#[test]
fn the_call_of_a_setup_file_and_the_block_of_a_script() {
    let setup = read("from setuptools import setup\nREQ = ['a>=1', 'b[c]']\nsetup(name='x', description='Does x.', install_requires=REQ, package_dir={'': 'src'}, entry_points={'console_scripts': ['x=x:main']})\n").setup.expect("a call");
    assert_eq!(setup.name.as_deref(), Some("x"));
    assert_eq!(setup.root.as_deref(), Some("src"));
    assert_eq!(
        setup.requires,
        [("a>=1".to_owned(), 2), ("b[c]".to_owned(), 2)]
    );
    assert_eq!(setup.scripts, [("x".to_owned(), "x:main".to_owned())]);
    let ini =
        read("from setuptools import setup\nsetup(entry_points='''\n[console_scripts]\na = b.c:d\n[other]\ne = f\n''')\n").setup;
    let ini = ini.expect("a call").scripts;
    assert_eq!(ini, [("a".to_owned(), "b.c:d".to_owned())]);
    assert_eq!(read("def setup(): pass\nsetup()\n").setup, None);
    let script = read("#!/usr/bin/env python\n# /// script\n# requires-python = \">=3.12\"\n# dependencies = [\n#   \"celery[redis]\",\n#   \"wandb\",\n# ]\n# ///\nimport wandb\n").script;
    assert_eq!(
        script,
        [("celery[redis]".to_owned(), 5), ("wandb".to_owned(), 6)]
    );
}

#[test]
fn the_services_of_aws_and_the_models_of_hugging_face() {
    let file = read(
        "import boto3\ns = boto3.client('s3')\nq = session.resource(service_name='sqs')\nx = boto3.client(name)\n",
    );
    assert_eq!(file.aws, [("s3".to_owned(), 2), ("sqs".to_owned(), 3)]);
    assert_eq!(read("client('s3')\n").aws, []);
    let model = |name: &str| read(&format!("M.from_pretrained({name})\n")).pretrained;
    assert_eq!(model("'acme/tiny'"), Some(1));
    assert_eq!(model("'./models/x'"), None);
    assert_eq!(model("path"), None);
}
