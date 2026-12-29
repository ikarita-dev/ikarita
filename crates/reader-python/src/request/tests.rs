use ikarita_model::{Facts, Stop, TableAccess};

use crate::apps::PyFiles;
use crate::paths::Repo;
use crate::{facts, run};

/// The facts of a FastAPI app with these files.
fn facts_of(files: &[(&str, &str)]) -> Facts {
    let mut files = files.to_vec();
    files.push(("requirements.txt", "fastapi\n"));
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(&files);
    let run = run::run(&repo, &mut code).expect("a run");
    facts::facts(&repo, &run, &code).expect("the facts")
}

fn short(stop: &Stop) -> String {
    format!("{}:{}", stop.path, stop.member.as_deref().unwrap_or("*"))
}

fn steps(facts: &Facts) -> Vec<String> {
    let all = facts.steps.iter();
    all.map(|own| format!("{} > {}", short(&own.from), short(&own.to)))
        .collect()
}

fn tables(facts: &Facts) -> Vec<String> {
    let all = facts.tables.iter();
    all.map(|own| {
        let sign = match own.access {
            TableAccess::Read => "reads",
            TableAccess::Write => "writes",
        };
        let line = own.place.line.unwrap_or(0);
        format!("{} {sign} {} :{line}", short(&own.from), own.table)
    })
    .collect()
}

fn ways(facts: &Facts) -> Vec<String> {
    let all = facts.ways_in.iter();
    all.map(|own| format!("{} runs {}", own.path, own.runs.as_deref().unwrap_or("-")))
        .collect()
}

fn starts(facts: &Facts) -> Vec<String> {
    let all = facts.starts.iter();
    all.map(|own| {
        let to = own.to.as_ref().map_or("?".to_owned(), short);
        format!("{} in {} to {to}", own.label, own.way_in)
    })
    .collect()
}

/// The form of a board with one function that holds each route.
const SERVER: &str = r#"
import asyncio
from fastapi import FastAPI
from . import store
from .db import Database

SAFE = {store.never, store.never_too}

class Board:
    def __init__(self, path):
        self.db = Database(path)

def create_app(board: Board) -> FastAPI:
    app = FastAPI()
    db = board.db

    async def current(request):
        return await db.write(store.authenticate, request)

    @app.get("/v1/health")
    async def health():
        await db.read(lambda c: c.execute("SELECT 1"))

    @app.post("/v1/read")
    async def read_all(request):
        p = await current(request)
        await db.write(store.mark_all_read, p)

    return app
"#;

const DB: &str = r#"
SCHEMA = """
CREATE TABLE people (id INTEGER);
CREATE TABLE marks_v2 (id INTEGER);
ALTER TABLE marks_v2 RENAME TO marks;
CREATE TABLE never (id INTEGER);
"""

class Database:
    def __init__(self, path):
        self.path = path

    async def read(self, fn, *args):
        return fn(None, *args)

    async def write(self, fn, *args):
        return self._run(fn, *args)

    def _run(self, fn, *args):
        return fn(None, *args)
"#;

const STORE: &str = r#"
PEOPLE = "SELECT * FROM people"

def authenticate(conn, request):
    return conn.execute(PEOPLE + " WHERE id = ?")

def mark_all_read(conn, p):
    for table in ("marks", "people"):
        conn.execute(f"DELETE FROM {table} WHERE id = ?", (p,))

def never(conn):
    conn.execute("SELECT * FROM never")

def never_too(conn):
    conn.execute("DELETE FROM never")
"#;

const MAIN: &str = r"
import uvicorn
from .server import Board, create_app

def main():
    uvicorn.run(create_app(Board('.')))
";

const SPACE: &str = r#"
import uvicorn
from .accounts import install as install_accounts
from ..server import Board, create_app

class Dispatcher:
    def __init__(self):
        self.inner = None

    async def start(self):
        board = Board(".")
        app = create_app(board)
        install_accounts(app, board)
        self.inner = app

uvicorn.Config(Dispatcher(), port=80)
"#;

const ACCOUNTS: &str = r#"
from fastapi import FastAPI
from ..server import Board
from .. import store

def install(app: FastAPI, board: Board) -> None:
    @app.get("/welcome")
    async def welcome():
        await board.db.read(store.authenticate)
"#;

fn board() -> Facts {
    facts_of(&[
        ("board/__init__.py", ""),
        ("board/server.py", SERVER),
        ("board/db.py", DB),
        ("board/store.py", STORE),
        ("board/main.py", MAIN),
        ("board/space/__init__.py", ""),
        ("board/space/app.py", SPACE),
        ("board/space/accounts.py", ACCOUNTS),
    ])
}

#[test]
fn an_app_of_one_function_has_its_steps_and_its_tables() {
    let facts = board();
    assert_eq!(
        starts(&facts),
        [
            "GET /v1/health in board/server.py to board/server.py:create_app.health",
            "POST /v1/read in board/server.py to board/server.py:create_app.read_all",
            "GET /welcome in board/space/app.py to board/space/accounts.py:install.welcome",
        ]
    );
    assert_eq!(
        steps(&facts),
        [
            "board/db.py:Database.write > board/db.py:Database._run",
            "board/server.py:create_app.current > board/db.py:Database.write",
            "board/server.py:create_app.current > board/store.py:authenticate",
            "board/server.py:create_app.health > board/db.py:Database.read",
            "board/server.py:create_app.read_all > board/db.py:Database.write",
            "board/server.py:create_app.read_all > board/server.py:create_app.current",
            "board/server.py:create_app.read_all > board/store.py:mark_all_read",
            "board/space/accounts.py:install.welcome > board/db.py:Database.read",
            "board/space/accounts.py:install.welcome > board/store.py:authenticate",
        ]
    );
    assert_eq!(
        tables(&facts),
        [
            "board/store.py:authenticate reads people :5",
            "board/store.py:mark_all_read writes marks :9",
            "board/store.py:mark_all_read writes people :9",
        ]
    );
}

#[test]
fn two_programs_are_two_ways_in_and_one_runs_the_other_one_too() {
    assert_eq!(
        ways(&board()),
        [
            "board/server.py runs -",
            "board/space/app.py runs board/server.py"
        ]
    );
}

#[test]
fn routers_and_depends_in_each_form() {
    let facts = facts_of(&[
        ("Dockerfile", "CMD [\"uvicorn\", \"web.main:app\"]\n"),
        (
            "schema.sql",
            "CREATE TABLE games (id INT);\nCREATE TABLE users (id INT);\n",
        ),
        (
            "web/main.py",
            "from fastapi import Depends, FastAPI\nfrom .routes import games\nfrom .deps import check\napp = FastAPI()\napp.include_router(games.router, prefix='/api', dependencies=[Depends(check)])\n",
        ),
        (
            "web/routes/games.py",
            "from fastapi import APIRouter, Depends\nfrom ..deps import get_db, Session, Users, UserDep\nrouter = APIRouter(prefix='/games')\n@router.get('')\ndef games(conn=Depends(get_db)):\n    return conn.execute('SELECT * FROM games')\n@router.get('/me')\ndef me(db: Session, users: Users = Depends(), user: UserDep = None):\n    return users.all()\n",
        ),
        (
            "web/deps.py",
            "from typing import Annotated\nfrom fastapi import Depends\ndef get_db():\n    yield connect()\ndef check(): pass\ndef user(): pass\nSession = Annotated[object, Depends(get_db)]\nUserDep = Annotated[object, Depends(user)]\nclass Users:\n    def __init__(self):\n        self.a = 1\n    def all(self):\n        return run('SELECT * FROM users')\n",
        ),
    ]);
    assert_eq!(
        starts(&facts),
        [
            "GET /api/games in web/main.py to web/routes/games.py:games",
            "GET /api/games/me in web/main.py to web/routes/games.py:me",
        ]
    );
    assert_eq!(facts.starts[0].through, ["web/routes/games.py"]);
    assert_eq!(
        steps(&facts),
        [
            "web/routes/games.py:games > web/deps.py:check",
            "web/routes/games.py:games > web/deps.py:get_db",
            "web/routes/games.py:me > web/deps.py:Users.__init__",
            "web/routes/games.py:me > web/deps.py:Users.all",
            "web/routes/games.py:me > web/deps.py:check",
            "web/routes/games.py:me > web/deps.py:get_db",
            "web/routes/games.py:me > web/deps.py:user",
        ]
    );
    assert_eq!(
        tables(&facts),
        [
            "web/deps.py:Users.all reads users :13",
            "web/routes/games.py:games reads games :6",
        ]
    );
    assert_eq!(ways(&facts), ["web/main.py runs -"]);
}

#[test]
fn an_app_that_no_program_starts_says_it() {
    let files = [(
        "main.py",
        "from fastapi import FastAPI\napp = FastAPI()\n@app.get('/')\ndef home(): pass\n",
    )];
    let facts = facts_of(&files);
    assert_eq!(ways(&facts), ["main.py runs -"]);
    let mut entries = facts.not_looked_for.iter();
    let own = entries.find(|own| own.text == super::NO_PROGRAM);
    assert_eq!(own.and_then(|own| own.place.as_ref()?.line), Some(2));
}
