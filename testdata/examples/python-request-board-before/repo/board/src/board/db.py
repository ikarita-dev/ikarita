import sqlite3

SCHEMA = """
CREATE TABLE IF NOT EXISTS members (id INTEGER PRIMARY KEY, name TEXT);
CREATE TABLE notes_v2 (id INTEGER PRIMARY KEY, body TEXT, author INTEGER REFERENCES members(id));
CREATE TABLE reactions (note INTEGER, member INTEGER);
CREATE TABLE marks (note INTEGER, member INTEGER);
CREATE TABLE old_queue (id INTEGER);
CREATE TABLE audit (what TEXT);
CREATE VIRTUAL TABLE notes_fts USING fts5(body);
"""

MOVES = [
    "ALTER TABLE notes_v2 RENAME TO notes",
    "DROP TABLE old_queue",
]


class Database:
    def __init__(self, path: str):
        self.path = path

    async def read(self, fn, *args):
        return self._run(fn, *args)

    async def write(self, fn, *args):
        return self._run(fn, *args)

    def _run(self, fn, *args):
        with sqlite3.connect(self.path) as conn:
            return fn(conn, *args)


def prepare(path: str):
    with sqlite3.connect(path) as conn:
        conn.executescript(SCHEMA)
        for move in MOVES:
            conn.execute(move)
