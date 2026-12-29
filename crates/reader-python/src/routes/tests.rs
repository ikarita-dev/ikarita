use crate::apps::PyFiles;
use crate::paths::Repo;
use crate::{facts, run};

const LIST: (&str, &str) = ("requirements.txt", "");

/// The entry points and the pages of a repository, each with its place, and
/// the entries of the routes with `?`.
pub(crate) fn items(files: &[(&str, &str)]) -> Vec<String> {
    let mut files = files.to_vec();
    files.push(LIST);
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(&files);
    let run = run::run(&repo, &mut code).expect("a run");
    let facts = facts::facts(&repo, &run, &code).expect("the facts");
    let mut found = Vec::new();
    for part in &facts.parts {
        for point in &part.entry_points {
            let line = point.place.line.unwrap_or(0);
            found.push(format!("{} {}:{line}", point.label, point.place.path));
        }
        for page in &part.pages {
            let name = part.name.as_str();
            let part = name.split_once(':').map_or(name, |(_, path)| path);
            found.push(format!("{} {part}", page.label));
        }
    }
    for entry in &facts.not_looked_for {
        if let Some(place) = &entry.place
            && entry.text != crate::request::NO_PROGRAM
        {
            let line = place.line.unwrap_or(0);
            found.push(format!("? {} {}:{line}", entry.text, place.path));
        }
    }
    found
}

#[test]
fn a_router_that_makes_a_circle_or_a_tree_stops() {
    let circle = items(&[(
        "a.py",
        "from fastapi import APIRouter\na = APIRouter(prefix='/a')\nb = APIRouter(prefix='/b')\na.include_router(b)\nb.include_router(a)\na.include_router(a)\n@a.get('/x')\ndef x(): pass\n",
    )]);
    assert!(circle.is_empty());
    // Each router is in the next one two times: 2^20 paths.
    let mut code = "from fastapi import APIRouter, FastAPI\nr0 = FastAPI()\n".to_owned();
    for at in 1..=20 {
        code += &format!(
            "r{at} = APIRouter()\nr{0}.include_router(r{at}, prefix='/a')\nr{0}.include_router(r{at}, prefix='/b')\n",
            at - 1
        );
    }
    code += "@r20.get('/x')\ndef x(): pass\n";
    assert_eq!(items(&[("a.py", &code)]).len(), 200);
}

#[test]
fn an_app_that_a_function_makes_and_a_class_of_the_app() {
    let found = items(&[
        (
            "app/__init__.py",
            "from fastapi import FastAPI\nfrom .api import Router\nclass Desk(FastAPI): pass\ndef create():\n    app = Desk()\n    return app\ndef get_router():\n    r = Router(prefix='/r')\n    @r.get('/x')\n    def x(): pass\n    return r\n",
        ),
        (
            "app/api.py",
            "from fastapi import APIRouter\nclass Router(APIRouter): pass\nclass Views:\n    def __init__(self):\n        self.router = Router()\n        self.router.add_api_route('/y', self.show)\n    def show(self): pass\n",
        ),
        (
            "main.py",
            "from app import create, get_router\napp = create()\napp.include_router(get_router(), prefix='/api')\n@app.get('/')\ndef home(): pass\n@other.get('/no')\ndef no(): pass\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "GET /api/r/x app/__init__.py:10",
            "GET /…/y app/api.py:6",
            "GET / main.py:5",
            "? routes whose path is not a fixed text app/api.py:5",
        ]
    );
}

#[test]
fn a_value_with_the_name_of_a_module() {
    let found = items(&[
        ("app/__init__.py", ""),
        (
            "app/main.py",
            "from fastapi import FastAPI\nfrom app.api.main import api\nfrom app.core import config\napp = FastAPI()\nprefix = '/a'\nif config.X:\n    prefix = '/b'\napp.include_router(api, prefix=prefix + config.settings.V)\n",
        ),
        ("app/api/__init__.py", ""),
        (
            "app/api/main.py",
            "from fastapi import APIRouter\napi = APIRouter()\nVERBS = ['GET', 'put']\n@api.api_route('/x', methods=VERBS)\ndef x(): pass\n",
        ),
        (
            "app/core/config.py",
            "class Base:\n    V: str = '/v1'\nclass Settings(Base): pass\nsettings = Settings()\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "GET /a/v1/x app/api/main.py:5",
            "PUT /a/v1/x app/api/main.py:5"
        ]
    );
}

#[test]
fn the_routes_of_flask_with_a_factory_and_a_loop() {
    let found = items(&[
        (
            "app.py",
            "from flask import Flask\nfrom views import make, bp\nfrom gone import other\ndef create():\n    app = Flask(__name__)\n    init(app)\n    return app\ndef init(app):\n    for b in [make(app), bp]:\n        app.register_blueprint(b)\n    app.register_blueprint(other)\n    app.add_url_rule('/f', 'f', gone.show)\n",
        ),
        (
            "views.py",
            "from flask import Blueprint\nbp = Blueprint('b', __name__, url_prefix='/b/')\ndef make(app):\n    m = Blueprint('m', __name__)\n    @m.route('m')\n    def show(): pass\n    return m\n@bp.route('/')\nclass List(MethodView):\n    def get(self): pass\n    def post(self): pass\n@bp.expose('/z')\ndef z(): pass\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "GET /b/ views.py:10",
            "GET /m views.py:6",
            "POST /b/ views.py:11",
            "? routes that a package adds app.py:11",
            "? routes that a package adds views.py:12",
            "? routes whose controller is not on the map app.py:12",
        ]
    );
}

#[test]
fn a_function_that_puts_something_before_a_path_keeps_its_end() {
    let found = items(&[
        (
            "app.py",
            "from flask import Flask\nfrom rules import scoped, plus, percent, other, turned\napp = Flask(__name__)\n@app.route(scoped('/login'))\ndef a(): pass\n@app.route(plus('v1', '/b'))\ndef b(): pass\n@app.route(percent('/c'))\ndef c(): pass\n@app.route(other('/d'))\ndef d(): pass\n@app.route(turned('/e'))\ndef e(): pass\n",
        ),
        (
            "rules.py",
            "def scoped(rule):\n    if X:\n        return '/<org>{}'.format(rule)\n    return rule\ndef plus(a, rule: str):\n    return f'/{a}{rule}'\ndef percent(rule):\n    return '/x%s' % rule\ndef other(rule):\n    return rule + '/'\ndef turned(rule):\n    rule = rule.upper()\n    return rule\n",
        ),
    ]);
    let routes: Vec<&String> = found
        .iter()
        .filter(|item| item.starts_with("GET"))
        .collect();
    assert_eq!(
        routes,
        [
            "GET /… app.py:11",
            "GET /…/b app.py:7",
            "GET /…/c app.py:9",
            "GET /…/login app.py:5",
        ]
    );
}
