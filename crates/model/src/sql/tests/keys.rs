//! The tables that point to another one (36c).

use crate::sql::Schema;

/// `to a, b from c`, with `?` at the end when it is open.
fn of(table: &str, texts: &[&str]) -> String {
    let mut schema = Schema::default();
    for text in texts {
        schema.read_at(text, &|line, _| Some(crate::Place::line("1.sql", line + 1)));
    }
    let own = schema.made(table).expect("a table");
    let own = own.relations.expect("SQL");
    let end = if own.is_open { " ?" } else { "" };
    format!("to {} from {}{end}", own.to.join(", "), own.from.join(", "))
}

const SHOP: &str = "CREATE TABLE books (id INT PRIMARY KEY);
    CREATE TABLE members (id INT PRIMARY KEY, friend INT REFERENCES members);
    CREATE TABLE loans (
        id INT CONSTRAINT one PRIMARY KEY,
        book_id INT NOT NULL REFERENCES public.books(id) ON DELETE CASCADE,
        member_id INT,
        CONSTRAINT by_member FOREIGN KEY (member_id) REFERENCES \"members\" (id)
    );";

fn after(table: &str, text: &str) -> String {
    of(table, &[SHOP, text])
}

#[test]
fn a_foreign_key_joins_two_tables() {
    assert_eq!(after("loans", ""), "to books, members from ");
    assert_eq!(after("books", ""), "to  from loans");
    // A table that points to itself is not in the tables that point to it.
    assert_eq!(after("members", ""), "to members from loans");
}

#[test]
fn each_later_statement_changes_the_keys() {
    for (text, own) in [
        ("ALTER TABLE loans DROP COLUMN book_id", "to members from "),
        (
            "ALTER TABLE loans DROP CONSTRAINT loans_book_id_fkey",
            "to members from ",
        ),
        (
            "ALTER TABLE loans DROP CONSTRAINT IF EXISTS by_member",
            "to books from ",
        ),
        (
            "ALTER TABLE loans DROP FOREIGN KEY by_member",
            "to books from ",
        ),
        (
            "ALTER TABLE loans DROP CONSTRAINT one",
            "to books, members from ",
        ),
        (
            "ALTER TABLE loans DROP CONSTRAINT IF EXISTS a_note",
            "to books, members from ",
        ),
        (
            "ALTER TABLE loans RENAME CONSTRAINT by_member TO x; ALTER TABLE loans DROP CONSTRAINT x",
            "to books from ",
        ),
        (
            "ALTER TABLE loans RENAME COLUMN book_id TO b; ALTER TABLE loans DROP COLUMN b",
            "to members from ",
        ),
        (
            "ALTER TABLE books RENAME TO volumes",
            "to members, volumes from ",
        ),
        ("DROP TABLE books CASCADE", "to members from "),
        (
            "ALTER TABLE books DROP COLUMN id CASCADE",
            "to members from ",
        ),
        (
            "ALTER TABLE loans DROP CONSTRAINT by_member,
          ADD CONSTRAINT by_member FOREIGN KEY (member_id) REFERENCES books (id)",
            "to books from ",
        ),
        (
            "ALTER TABLE loans ADD COLUMN IF NOT EXISTS member_id INT REFERENCES books",
            "to books, members from ",
        ),
    ] {
        assert_eq!(after("loans", text), own, "{text}");
    }
    let text = "ALTER TABLE books ADD COLUMN owner INT REFERENCES members (id) ON DELETE SET NULL";
    assert_eq!(after("books", text), "to members from loans");
    assert_eq!(after("members", text), "to members from books, loans");
    // The table that takes the place of another one, as in SQLite.
    let text = "CREATE TABLE new_books (id INT, up INT REFERENCES new_books); DROP TABLE books;
        ALTER TABLE new_books RENAME TO books";
    assert_eq!(after("books", text), "to books from loans");
}

#[test]
fn a_key_that_is_not_certain_is_not_in_a_list() {
    for (text, own) in [
        (
            "DO $$ BEGIN ALTER TABLE books ADD FOREIGN KEY (id) REFERENCES members (id); END $$",
            "to  from loans ?",
        ),
        (
            "DO $$ BEGIN ALTER TABLE loans DROP CONSTRAINT loans_book_id_fkey; END $$",
            "to  from  ?",
        ),
        (
            "ALTER TABLE loans DROP CONSTRAINT loans_ibfk_1",
            "to  from  ?",
        ),
        (
            "ALTER TABLE books DROP CONSTRAINT books_pkey CASCADE",
            "to  from  ?",
        ),
        (
            "DO $$ BEGIN EXECUTE 'ALTER TABLE loans DROP CONSTRAINT ' || a; END $$",
            "to  from  ?",
        ),
        (
            "DO $$ BEGIN EXECUTE format('ALTER TABLE %I DROP CONSTRAINT %I', a, b); END $$",
            "to  from  ?",
        ),
        (
            "DO $$ BEGIN EXECUTE 'ALTER TABLE loans DROP CONSTRAINT loans_note_check'; END $$",
            "to  from loans",
        ),
    ] {
        assert_eq!(after("books", text), own, "{text}");
    }
    assert_eq!(after("loans", "DROP TABLE books"), "to members from  ?");
    let hole = format!(
        "ALTER TABLE books ADD COLUMN a INT REFERENCES {}",
        crate::HOLE
    );
    assert_eq!(after("members", &hole), "to members from loans ?");
    let two = "CREATE TABLE IF NOT EXISTS loans (id INT, book_id INT REFERENCES books(id))";
    assert_eq!(after("loans", two), "to books from  ?");
    // PostgreSQL 11 names this key `notes_a_fkey`.
    let pair = "CREATE TABLE notes (a INT, b INT, FOREIGN KEY (a, b) REFERENCES books (id, x));
        ALTER TABLE notes DROP CONSTRAINT notes_a_fkey";
    assert_eq!(after("notes", pair), "to  from  ?");
    // MySQL makes no key of `REFERENCES` in a column.
    let mysql = "CREATE TABLE notes (a INT REFERENCES books (id), b INT,
        KEY by_b (b), CONSTRAINT x FOREIGN KEY by_b (b) REFERENCES members (id)) ENGINE=InnoDB";
    assert_eq!(after("notes", mysql), "to members from  ?");
}
