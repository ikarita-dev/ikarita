use ikarita_model::{Facts, Stop, TableAccess};

use crate::apps::PyFiles;
use crate::paths::Repo;
use crate::{facts, run};

mod board;
mod django;
mod django_gives;
mod django_guards;
mod django_tags;
mod django_views;
mod limits;
mod names;
mod orm;
mod print;
mod unread;

/// The facts of a FastAPI app with these files.
fn facts_of(files: &[(&str, &str)]) -> Facts {
    let mut files = files.to_vec();
    files.push(("requirements.txt", "fastapi\n"));
    facts_in(&files)
}

fn facts_in(files: &[(&str, &str)]) -> Facts {
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(files);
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

/// The tables of `GET /` of one file.
fn tables_of(code: &str) -> Vec<String> {
    let start = "from fastapi import FastAPI\napp = FastAPI()\n";
    let schema = "CREATE TABLE a (id INT);\nCREATE TABLE b (id INT);\nCREATE TABLE c (id INT);\n";
    let facts = facts_of(&[
        ("main.py", &format!("{start}{code}")),
        ("schema.sql", schema),
    ]);
    let all = facts.tables.iter();
    let mut found: Vec<String> = all.map(|own| own.table.clone()).collect();
    found.extend(facts.open_queries.iter().map(|_| "?".to_owned()));
    found.sort();
    found.dedup();
    found
}

#[test]
fn a_function_in_a_list_is_a_step_only_when_the_code_calls_the_item() {
    let steps = "def one(c): c.run('SELECT * FROM a')\ndef two(c): c.run('SELECT * FROM b')\n";
    let home = "@app.get('/')\ndef home(kind):\n";
    let cases = [
        ("SAFE = {one, two}\n", "    return kind in SAFE\n", &[][..]),
        (
            "ALL = [one, two]\n",
            "    for run in ALL: run(1)\n",
            &["a", "b"],
        ),
        (
            "",
            "    all = [('x', one)]\n    for name, run in all:\n        run(1)\n",
            &["a"],
        ),
        (
            "BY = {'x': ('X', one), 'y': ('Y', two)}\n",
            "    name, run = BY[kind]\n    run(1)\n",
            &["a", "b"],
        ),
        ("BY = {'y': two}\n", "    BY[kind](1)\n", &["b"]),
        (
            "BY = {'x': ('X', one)}\n",
            "    all = [BY[kind]]\n    for at, (name, run) in enumerate(all, 1): run(1)\n",
            &["a"],
        ),
        (
            "BY = {'x': one, 'y': two}\n",
            "    for name, run in BY.items(): run(1)\n",
            &["a", "b"],
        ),
        (
            "",
            "    run = one if kind else two\n    run(1)\n",
            &["a", "b"],
        ),
    ];
    for (top, body, expected) in cases {
        let code = format!("{steps}{top}{home}{body}");
        assert_eq!(tables_of(&code), expected, "{code}");
    }
}

/// Each line gives `rows` a part of itself. The search went through each of
/// them again at each depth: 14 lines needed hours, and now less than a second.
#[test]
fn a_name_that_takes_a_part_of_itself_many_times_ends() {
    let home =
        "@app.get('/')\ndef home(kind, c):\n    rows = ['SELECT * FROM a', 'SELECT * FROM b']\n";
    let lines = "    rows = rows[1:]\n".repeat(14);
    let code = format!("{home}{lines}    c.run(rows[kind])\n");
    assert_eq!(tables_of(&code), ["a", "b"]);
}

#[test]
fn the_text_of_a_query_in_each_form() {
    let home = "@app.get('/')\ndef home(kind, c):\n";
    let cases = [
        (
            "Q = 'SELECT * FROM a'\n",
            "    c.run(Q + ' JOIN b')\n",
            &["a", "b"][..],
        ),
        (
            "",
            "    for t in ('a', 'b'): c.run(f'DELETE FROM {t}')\n",
            &["a", "b"],
        ),
        (
            "",
            "    c.run('SELECT * FROM a' + (' JOIN b' if kind else ''))\n",
            &["a", "b"],
        ),
        ("", "    c.run(f'SELECT * FROM {kind}')\n", &["?"]),
        ("", "    c.run('SELECT * FROM %s' % 'a')\n", &["a"]),
        ("", "    c.run('SELECT * FROM {}'.format(kind))\n", &["?"]),
        (
            "",
            "    c.run('WITH b AS (SELECT * FROM a) SELECT * FROM b')\n",
            &["a"],
        ),
        (
            "",
            "    part = 'EXISTS (SELECT 1 FROM a)'\n    c.run(part)\n",
            &["a"],
        ),
        ("", "    c.run('SELECT * FROM other_app')\n", &[]),
        ("", "    'Select a row from a list, from b'\n", &[]),
        (
            "def q(): return 'SELECT * FROM a'\n",
            "    c.run(q())\n",
            &["a"],
        ),
    ];
    for (top, body, expected) in cases {
        let code = format!("{top}{home}{body}");
        assert_eq!(tables_of(&code), expected, "{code}");
    }
}

#[test]
fn a_router_of_a_list_comes_in_at_the_one_app() {
    let facts = facts_of(&[
        (
            "web/main.py",
            "from fastapi import FastAPI\nfrom .all import ROUTERS\napp = FastAPI()\nfor own in ROUTERS:\n    app.include_router(own.router)\n",
        ),
        (
            "web/all.py",
            "from . import a\nROUTERS = [Spec(a.router)]\n",
        ),
        (
            "web/a.py",
            "from fastapi import APIRouter\nrouter = APIRouter()\n@router.get('/x')\ndef x(): pass\n",
        ),
        ("run.sh", "uvicorn web.main:app\n"),
    ]);
    assert_eq!(starts(&facts), ["GET /…/x in web/main.py to web/a.py:x"]);
    assert_eq!(ways(&facts), ["web/main.py runs -"]);
}

/// The place is where a function names the text: the line of the constant is
/// in no function, and a person looks for the call.
#[test]
fn a_query_in_a_constant_has_the_line_that_names_it() {
    let facts = facts_of(&[
        (
            "schema.sql",
            "CREATE TABLE a (id INT);\nCREATE TABLE b (id INT);\n",
        ),
        ("texts.py", "ALL = \"\"\"\n  SELECT * FROM a\"\"\"\n"),
        (
            "main.py",
            "from fastapi import FastAPI\nimport texts\napp = FastAPI()\nTWO = 'DELETE FROM b'\n@app.get('/')\ndef home(c):\n    c.run(\n        1,\n        TWO)\n    return [own for own in c.run(texts.ALL, {'x': 1})]\n",
        ),
    ]);
    assert_eq!(
        tables(&facts),
        ["main.py:home reads a :10", "main.py:home writes b :7"]
    );
}
