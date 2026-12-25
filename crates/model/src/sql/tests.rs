use super::*;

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
