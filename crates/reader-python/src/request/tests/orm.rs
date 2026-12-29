//! The tables of SQLAlchemy and SQLModel (33l): the forms that the example
//! `python-request-orm` does not have, and each form that must give nothing.

use super::{facts_of, tables};

const MODELS: &str = "\
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column
class Base(DeclarativeBase): pass
class Cat(Base):
    __tablename__ = 'cats'
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
class Dog(Base):
    __tablename__ = 'dogs'
    id: Mapped[int] = mapped_column(primary_key=True)
";
const APP: &str = "\
from fastapi import FastAPI
from sqlalchemy import delete, func, insert, select, text, update
from sqlalchemy.orm import Session
from models import Cat, Dog
app = FastAPI()
@app.get('/')
def home(request, name: str, db: Session, other):
";

/// The uses of one function with these lines, and the number of the queries
/// that the map cannot name.
fn home(code: &str) -> (Vec<String>, usize) {
    let facts = facts_of(&[("models.py", MODELS), ("main.py", &format!("{APP}{code}"))]);
    let all = tables(&facts).into_iter();
    let uses = all.map(|own| {
        let own = own.trim_start_matches("main.py:home ");
        own.split(" :").next().unwrap_or_default().to_owned()
    });
    let mut uses: Vec<String> = uses.collect();
    uses.dedup();
    (uses, facts.open_queries.len())
}

fn check(cases: &[(&str, &[&str])]) {
    for (code, uses) in cases {
        let (found, open) = home(code);
        assert_eq!(
            (&found[..], open),
            (
                &uses.iter().map(|own| (*own).to_owned()).collect::<Vec<_>>()[..],
                0
            ),
            "{code}"
        );
    }
}

/// A condition of the query that writes is no read. Another query of the same
/// table in the same function is one, before or after it.
#[test]
fn a_function_that_writes_a_table_can_read_it_too() {
    check(&[
        (
            " db.execute(delete(Cat).where(Cat.name == name))\n",
            &["writes cats"],
        ),
        (
            " own = Cat.name == name\n db.execute(update(Cat).where(own).values(name=''))\n",
            &["writes cats"],
        ),
        (
            " db.execute(delete(Cat).where(Cat.name == name))\n db.scalar(select(Cat.id).where(Cat.name == name))\n",
            &["reads cats", "writes cats"],
        ),
        (
            " n = db.scalar(select(func.count(Cat.id)))\n db.execute(delete(Cat).where(Cat.name == name))\n",
            &["reads cats", "writes cats"],
        ),
        (
            " db.execute(delete(Cat).where(Cat.id.in_(select(Dog.id))))\n",
            &["writes cats", "reads dogs"],
        ),
        (
            " db.query(Cat).filter(Cat.name == name).delete()\n db.query(Cat).count()\n",
            &["reads cats", "writes cats"],
        ),
    ]);
}

#[test]
fn a_row_has_the_table_of_the_query_that_gives_it() {
    check(&[
        (
            " cat = db.get(Cat, 1)\n cat.name = name\n",
            &["reads cats", "writes cats"],
        ),
        (
            " cat = db.query(Cat).first()\n db.delete(cat)\n",
            &["reads cats", "writes cats"],
        ),
        (
            " for cat in db.scalars(select(Cat).where(Cat.id > 1)).all():\n  cat.name += name\n",
            &["reads cats", "writes cats"],
        ),
        (" db.add_all([Cat(name=name)])\n", &["writes cats"]),
        (
            " db.execute(insert(Cat).values(name=name))\n",
            &["writes cats"],
        ),
        (" db.execute(text('SELECT * FROM cats'))\n", &["reads cats"]),
    ]);
}

/// A false table is worse than none.
#[test]
fn what_is_no_query_gives_no_table() {
    check(&[
        (" return isinstance(name, Cat)\n", &[]),
        // The row never gets to the database.
        (" return Cat(name=name)\n", &[]),
        // Other objects have the methods of a session too.
        (" request.session.get(name)\n", &[]),
        (" request.names.add(name)\n", &[]),
        (" kept = set()\n kept.add(Cat(name=name))\n", &[]),
    ]);
}

#[test]
fn a_query_of_an_unknown_class_is_never_silent() {
    for code in [
        " db.delete(other)\n",
        " db.execute(select(other))\n",
        " db.execute(delete(other))\n",
        " db.query(other).all()\n",
        " db.get(other, 1)\n",
    ] {
        assert_eq!(home(code), (Vec::new(), 1), "{code}");
    }
}

/// The app gets an object by its `Protocol`: the map must not look as if
/// nobody uses the tables.
#[test]
fn an_app_that_the_map_cannot_follow_to_its_tables_says_so() {
    let code = "\
from typing import Protocol
from fastapi import Depends, FastAPI
class Store(Protocol):
    def all(self): ...
def store() -> Store: ...
app = FastAPI()
@app.get('/')
def home(store: Store = Depends(store)):
    return store.all()
";
    let facts = facts_of(&[("models.py", MODELS), ("main.py", code)]);
    assert_eq!(tables(&facts), [""; 0]);
    let [own] = &facts.not_followed[..] else {
        panic!("one App");
    };
    assert_eq!(own.unread, ["the map cannot follow them to the 2 tables"]);
    let mut entries = facts.not_looked_for.iter();
    let own = entries.find(|own| own.text == crate::request::PROTOCOL);
    let place = own.and_then(|own| own.place.as_ref());
    assert_eq!(place.and_then(|own| own.line), Some(8));
    // The card says "Perhaps it uses some", and names no library.
    let limits = facts.way_limits.expect("the limits");
    assert_eq!(limits.builders, [""]);
}

/// The first page of a table is the docstring of its own class, and never a
/// text that only repeats the name.
#[test]
fn a_docstring_of_the_class_says_what_the_table_is_for() {
    let words = |doc: &str| {
        let models = MODELS.replace(
            "    __tablename__ = 'cats'\n",
            &format!("    {doc}\n    __tablename__ = 'cats'\n"),
        );
        let code = format!("{APP} db.execute(select(Cat))\n");
        let facts = facts_of(&[("models.py", &models), ("main.py", &code)]);
        let own = facts.tables_made.iter().find(|own| own.table == "cats");
        let words = own.expect("the table").words.clone()?;
        assert!(words.in_class && !words.in_database);
        assert_eq!(words.place.line, Some(4));
        Some(words.text)
    };
    let own = words("'''The cats of the shop.\n\n    Each one has a name.\n    '''");
    assert_eq!(
        own.as_deref(),
        Some("The cats of the shop.\n\nEach one has a name.")
    );
    for none in [
        "'''Cat'''",
        "'''Cat model.'''",
        "id2 = 1",
        "note = '''The cats.'''",
    ] {
        assert_eq!(words(none), None, "{none}");
    }
}

/// A name that a function makes is no name of the map.
#[test]
fn a_table_whose_name_the_code_makes_has_a_word() {
    let models = "\
from sqlalchemy.orm import DeclarativeBase, declared_attr
from names import snake
class Base(DeclarativeBase):
    @declared_attr
    def __tablename__(cls): return snake(cls.__name__)
class Cat(Base):
    id = 1
";
    let code = format!(
        "{}{}",
        APP.replace("Cat, Dog", "Cat"),
        " db.execute(select(Cat))\n"
    );
    let facts = facts_of(&[("models.py", models), ("main.py", &code)]);
    assert_eq!(tables(&facts), [""; 0]);
    assert_eq!(facts.open_queries.len(), 1);
    let mut entries = facts.not_looked_for.iter();
    assert!(entries.any(|own| own.text == crate::request::NO_NAME));
}
