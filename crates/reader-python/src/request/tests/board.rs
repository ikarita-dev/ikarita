//! An app that one function makes, with two programs (33k).

use ikarita_model::Facts;

use super::{facts_of, starts, steps, tables, ways};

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
