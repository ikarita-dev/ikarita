NOTE_SELECT = "SELECT n.id, n.body FROM notes n JOIN members m ON m.id = n.author"


def authenticate(conn, token):
    return conn.execute("SELECT id FROM members WHERE name = ?", (token,)).fetchone()


def notes(conn, only_marked=False):
    sql = NOTE_SELECT + (" JOIN marks k ON k.note = n.id" if only_marked else "")
    return conn.execute(sql).fetchall()


def add_note(conn, body, author):
    conn.execute("INSERT INTO notes (body, author) VALUES (?, ?)", (body, author))
    _log(conn, "add")


def remove_note(conn, note):
    for table in ("reactions", "marks"):
        conn.execute(f"DELETE FROM {table} WHERE note = ?", (note,))
    conn.execute("DELETE FROM notes WHERE id = ?", (note,))


def search(conn, words):
    return conn.execute(
        "WITH found AS (SELECT rowid FROM notes_fts WHERE notes_fts MATCH ?)"
        " SELECT * FROM found",
        (words,),
    ).fetchall()


def forget(conn, member):
    conn.execute("DELETE FROM members WHERE id = ?", (member,))


def _log(conn, what):
    conn.execute("INSERT INTO audit (what) VALUES (?)", (what,))
