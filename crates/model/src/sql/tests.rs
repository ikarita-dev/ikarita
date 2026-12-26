mod columns;
mod keys;

use super::*;
use crate::{Place, TableMade};

/// `r books` and `w loans` for each table of the text.
fn of(text: &str) -> Vec<String> {
    let sign = |access| match access {
        TableAccess::Read => 'r',
        TableAccess::Write => 'w',
    };
    let named = tables(text).named;
    named
        .iter()
        .map(|own| format!("{} {}", sign(own.access), own.table))
        .collect()
}

#[test]
fn what_a_statement_reads_and_writes() {
    for (text, expected) in [
        ("SELECT id FROM books WHERE id = $1", vec!["r books"]),
        (
            "select b.id from books b, loans as l join members m on 1",
            vec!["r books", "r loans", "r members"],
        ),
        (
            "INSERT INTO loans (book_id) VALUES ($1) ON CONFLICT DO UPDATE SET x = 1",
            vec!["w loans"],
        ),
        (
            "INSERT OR IGNORE INTO loans SELECT * FROM old_loans",
            vec!["w loans", "r old_loans"],
        ),
        (
            "UPDATE ONLY books AS b SET title = 'from x' FROM loans",
            vec!["w books", "r loans"],
        ),
        (
            "DELETE FROM shop.\"Loans\" USING books",
            vec!["w Loans", "r books"],
        ),
        ("SELECT 1 FROM books FOR UPDATE", vec!["r books"]),
        (
            "SELECT a IS DISTINCT FROM b FROM books -- FROM notes\n",
            vec!["r books"],
        ),
        (
            "WITH late (id) AS (SELECT id FROM loans) SELECT * FROM late",
            vec!["r loans"],
        ),
        ("TRUNCATE TABLE loans", vec!["w loans"]),
        (" LEFT JOIN members ON 1", vec!["r members"]),
        ("SELECT * FROM (SELECT 1) x", vec![]),
        ("update books failed", vec![]),
    ] {
        assert_eq!(of(text), expected, "{text}");
    }
}

#[test]
fn a_name_that_is_not_fixed_makes_the_text_open() {
    let found = tables("SELECT * FROM … WHERE id = 1");
    assert!(found.open && found.complete && found.named.is_empty());
    for (text, open) in [
        ("SELECT 1 FROM books … WHERE id = 1", true),
        ("SELECT 1 FROM books AS b … LIMIT 1", true),
        ("SELECT 1 FROM books b JOIN loans … ", true),
        ("SELECT 1 FROM books WHERE … ORDER BY …", false),
        ("SELECT … FROM books b", false),
    ] {
        assert_eq!(tables(text).open, open, "{text}");
    }
}

#[test]
fn the_tables_of_the_migrations() {
    let mut schema = Schema::default();
    assert!(schema.is_empty());
    schema.read("CREATE TABLE IF NOT EXISTS \"Books\" (id int); create table loans_new (x);");
    schema.read("CREATE TABLE loans (a); DROP TABLE loans; ALTER TABLE loans_new RENAME TO loans;");
    schema
        .read("CREATE INDEX by_title ON books (title); CREATE VIRTUAL TABLE search USING fts5(x)");
    assert_eq!(schema.table("books"), Some("Books"));
    assert_eq!(schema.table("LOANS"), Some("loans"));
    assert_eq!(schema.table("search"), Some("search"));
    assert_eq!(schema.table("loans_new"), None);
    assert_eq!(schema.table("by_title"), None);
}

#[test]
fn the_part_that_undoes_a_migration_does_not_count() {
    for down in ["-- +goose Down", "-- +migrate Down", "--migrate:down"] {
        let text = format!("CREATE TABLE books (id INT);\n{down}\nDROP TABLE books;\n");
        let mut schema = Schema::default();
        schema.read(without_down(&text));
        assert_eq!(schema.table("BOOKS"), Some("books"), "{down}");
    }
}

#[test]
fn a_known_table_ends_before_a_part_that_is_not_known() {
    let mut schema = Schema::default();
    schema.read("CREATE TABLE books (id INT)");
    assert_eq!(
        schema.with_ends("SELECT id FROM books…, old_books… WHERE …"),
        "SELECT id FROM books …, old_books… WHERE …"
    );
}

/// The tables of these migrations; the file `n` has the name `n.sql`.
fn made(files: &[&str], table: &str) -> Option<TableMade> {
    let mut schema = Schema::default();
    for (at, text) in files.iter().enumerate() {
        let path = format!("{}.sql", at + 1);
        schema.read_at(text, &|line, _| Some(Place::line(&path, line + 1)));
    }
    schema.made(table)
}

fn places(own: &TableMade) -> Vec<String> {
    let all = own.places.iter();
    all.map(|own| format!("{}:{}", own.path, own.line.unwrap_or_default()))
        .collect()
}

#[test]
fn the_place_of_a_table_is_the_statement_that_makes_the_one_that_exists_now() {
    let own = |files: &[&str]| places(&made(files, "books").expect("a table"));
    let first = "CREATE TABLE a (id INT);\n\nCREATE TABLE shop.books (id INT);\n";
    assert_eq!(own(&[first]), ["1.sql:3"]);
    // Dropped and made again.
    let again = "DROP TABLE books;\nCREATE TABLE books (id INT);";
    assert_eq!(own(&[first, again]), ["2.sql:2"]);
    // Another name: SQLite makes a new table to change a column.
    let copy = "CREATE TABLE books_new (id INT);\nDROP TABLE books;\nALTER TABLE books_new RENAME TO books;";
    assert_eq!(own(&[first, copy]), ["2.sql:1"]);
    let was = |files: &[&str]| made(files, "books").expect("a table").was;
    assert_eq!(was(&[first, copy]).as_deref(), Some("books_new"));
    assert_eq!(was(&[first]), None);
    // Two folders for two databases: the code does not say which one runs.
    assert_eq!(
        own(&[first, "create table if not exists Books (id INT)"]),
        ["1.sql:3", "2.sql:1"]
    );
    assert_eq!(made(&[first, "DROP TABLE books"], "books"), None);
    assert_eq!(made(&[first], "none"), None);
    // A table that is only in a new name, with no place.
    assert_eq!(made(&["ALTER TABLE x RENAME TO y"], "y"), None);
}

#[test]
fn the_words_of_a_table_are_the_ones_of_its_author() {
    let words = |text: &str| made(&[text], "books").expect("a table").words;
    let above = words("SELECT 1;\n-- The books of the library.\n--   One row for each copy.\nCREATE TABLE books (id INT);").expect("words");
    assert_eq!(
        above.text,
        "The books of the library.\nOne row for each copy."
    );
    assert!(!above.in_database && above.place == Place::line("1.sql", 4));
    let block = "/*\n * The books.\n */\nCREATE TABLE books (id INT);";
    assert_eq!(words(block).expect("words").text, "The books.");
    for text in [
        "-- The start of the file.\n\nCREATE TABLE books (id INT);",
        "-- +goose Up\nCREATE TABLE books (id INT);",
        "-- Add migration script here\nCREATE TABLE books (id INT);",
        "-- 0001_init.up.sql\nCREATE TABLE books (id INT);",
        "-- Books\nCREATE TABLE books (id INT);",
        "-- ==========\nCREATE TABLE books (id INT);",
        "-- DROP TABLE books;\nCREATE TABLE books (id INT);",
        "SELECT 1; -- a\nCREATE TABLE a (id INT); CREATE TABLE books (id INT);",
    ] {
        assert_eq!(words(text), None, "{text}");
    }
    let text = "-- Above it.\nCREATE TABLE books (id INT);\nCOMMENT ON TABLE public.books IS 'The reader''s books';";
    let own = words(text).expect("words");
    assert_eq!(
        (own.text.as_str(), own.in_database),
        ("The reader's books", true)
    );
    assert_eq!(own.place, Place::line("1.sql", 3));
    let gone = format!("{text}\nCOMMENT ON TABLE books IS NULL;");
    assert_eq!(words(&gone).expect("words").text, "Above it.");
}

#[test]
fn the_migrations_run_in_the_order_of_their_numbers() {
    let all = [
        "m/10_b.sql",
        "m/2_a.sql",
        "m/2_a.down.sql",
        "tests/1.sql",
        "a.rs",
        "m/1_c.sql",
    ];
    let all = all.map(str::to_owned);
    let own: Vec<&String> = schema_files(all.iter());
    assert_eq!(own, ["m/1_c.sql", "m/2_a.sql", "m/10_b.sql"]);
}
