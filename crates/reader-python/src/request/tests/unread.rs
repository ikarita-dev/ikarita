//! The queries whose text the code does not say (33k): the card of the address
//! says how many there are, and says nothing for a text that the map reads.

use super::facts_of;
use crate::request::OPEN_TABLE;

/// The lines of the queries that the map cannot read, and how many of them the
/// first page has. `code` starts at line 4 of the file.
fn unread(code: &str) -> (Vec<u32>, usize) {
    let app = "from fastapi import FastAPI\nimport sqlite3\napp = FastAPI()\n";
    let facts = facts_of(&[
        ("schema.sql", "CREATE TABLE cats (id INT);\n"),
        ("main.py", &format!("{app}{code}")),
    ]);
    let all = facts.open_queries.iter();
    let lines = all.filter_map(|own| own.place.line).collect();
    let entries = facts.not_looked_for.iter();
    let entries = entries.filter(|own| own.text == OPEN_TABLE);
    (lines, entries.count())
}

/// The lines of one function that answers, with these lines as its code.
fn home(code: &str) -> Vec<u32> {
    unread(&format!("@app.get('/')\ndef home(request, conn):\n{code}")).0
}

#[test]
fn a_query_with_an_unknown_text_is_never_silent() {
    let cases = [
        " conn.execute(request.text)\n",
        " conn.cursor().execute(request.text)\n",
        " c = conn.cursor()\n c.execute(request.text)\n",
        " conn.execute(sql=request.text)\n",
        " q = build(request)\n conn.execute(q)\n",
        " conn.execute(f'{request.start} WHERE id = 1')\n",
        " conn.executemany(request.text, [])\n",
    ];
    for code in cases {
        assert_eq!(home(code).len(), 1, "{code}");
    }
}

#[test]
fn a_text_that_the_map_reads_has_no_word() {
    let cases = [
        " conn.execute('SELECT * FROM cats')\n",
        " conn.execute('PRAGMA foreign_keys = ON')\n",
        " q = 'SELECT * FROM cats'\n q += ' LIMIT 1'\n conn.execute(q)\n",
        " conn.execute(' (SELECT * FROM cats) '.strip()[1:-1])\n",
        " count = lambda sql: conn.execute(sql).fetchone()[0]\n count('SELECT 1 FROM cats')\n",
        // Other objects have `execute` too.
        " request.tool.execute(request.text)\n",
        " conn.execute()\n",
    ];
    for code in cases {
        assert_eq!(home(code), [0; 0], "{code}");
    }
}

/// The call and its text are on two lines, and the query is one.
#[test]
fn a_query_with_an_unknown_table_counts_one_time() {
    let code = " conn.execute(\n  f'SELECT * FROM {request.table}',\n )\n";
    assert_eq!(home(code), [7]);
}

#[test]
fn the_caller_says_the_text() {
    let code = "\
class Store:
    def all(self, sql, *args):
        return self.conn.execute(sql, args)
    def some(self, sql):
        return self.all(sql + ' LIMIT 1')
store = Store()
@app.get('/')
def home(request):
    store.all('SELECT * FROM cats')
    store.some('SELECT * FROM cats')
    store.some(request.text)
    count = lambda sql: store.conn.execute(sql)
    count(request.text)
";
    // Lines 14 and 16 give a text that nobody knows.
    assert_eq!(unread(code).0, [14, 16]);
}

#[test]
fn a_function_with_no_caller_on_the_way_says_it_itself() {
    let code = "\
def ask(conn, sql):
    return conn.execute(sql)
@app.get('/')
def home(db, request):
    return db.run(ask, request.text)
";
    assert_eq!(unread(code).0, [5]);
}

#[test]
fn a_query_that_a_library_builds_is_on_the_card_and_not_on_the_first_page() {
    let code = "\
from sqlalchemy import select, text
@app.get('/')
def home(session, User):
    query = select(User)
    query = query.where(User.id == 1)
    session.execute(query)
    session.execute(select(User).limit(1))
    session.execute(text('SELECT * FROM cats'))
";
    assert_eq!(unread(code), (vec![9, 10], 0));
}
