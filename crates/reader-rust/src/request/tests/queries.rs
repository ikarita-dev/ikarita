//! The queries whose table the code does not say, and the lines of the
//! functions (35a).

use super::facts_with;

const START: &str = "fn r() { Router::new().route(\"/\", get(h)); }\n\
    const SCHEMA: &str = \"CREATE TABLE books (id);\";\n\
    const ALL: &str = \"SELECT * FROM books\";\n";

/// The lines of the open queries of the handler `h`; the code of a case
/// starts at line 4.
fn open(library: &str, code: &str) -> Vec<u32> {
    let text = format!("{START}{code}");
    let (_, request) = facts_with(&["axum", library], &[("src/lib.rs", &text)]);
    let all = request.open_queries.iter();
    all.filter_map(|own| own.place.line).collect()
}

#[test]
fn a_query_with_a_known_text_is_no_gap() {
    for code in [
        "async fn h() { sqlx::query(\"SELECT 1 FROM books\").execute(&pool); }",
        "async fn h() { sqlx::query_as::<_, B>(ALL).fetch_all(&pool); }",
        "async fn h() { let sql = format!(\"SELECT {} FROM books\", x()); sqlx::query(&sql); }",
        "async fn h() { let mut sql = make(); sql += \"FROM books\"; sqlx::query(&sql); }",
        "async fn h() { ask(ALL); } async fn ask(sql: &str) { sqlx::query(sql).execute(&pool); }",
        "async fn h() { sqlx::query(text()); } fn text() -> String { \"SELECT 1 FROM books\".into() }",
    ] {
        assert!(open("sqlx", code).is_empty(), "{code}");
    }
}

#[test]
fn a_query_whose_text_the_code_does_not_say_is_a_gap() {
    for (code, line) in [
        (
            "async fn h() {\n sqlx::query(&other::text()).execute(&pool); }",
            5,
        ),
        (
            "async fn h() {\n sqlx::query_as(Self::Dialect::ALL).fetch(&pool); }",
            5,
        ),
        (
            "async fn h(s: Saved) {\n\n sqlx::query(&s.sql).execute(&pool); }",
            6,
        ),
        // The caller has the gap, and not the function that asks.
        (
            "async fn h(s: Saved) {\n ask(&s.sql); }\nasync fn ask(sql: &str) { more(sql) }\nfn more(q: &str) { sqlx::query(q); }",
            5,
        ),
        (
            "struct Db; impl Db { fn ask(&self, sql: &str) { sqlx::query(sql); } }\nasync fn h(d: Db, s: Saved) {\n d.ask(&s.sql); }",
            6,
        ),
    ] {
        assert_eq!(open("sqlx", code), [line], "{code}");
    }
    let row = "async fn h(c: Conn, s: Saved) {\n c.query_row(&s.sql, [], |row| row.get(0)); }";
    assert_eq!(open("rusqlite", row), [5]);
    // With no library of a database it is another `prepare`.
    assert!(open("serde", "async fn h(c: Conn) { c.prepare(&c.x); }").is_empty());
}

#[test]
fn a_function_that_calls_itself_ends() {
    let code = "async fn h(s: Saved) { a(&s.x); } fn a(x: &str) { b(x); a(x); a(x); } fn b(x: &str) { a(x); b(x); }";
    assert!(open("sqlx", code).is_empty());
}

#[test]
fn the_query_of_a_library_that_writes_it_is_a_gap_of_its_function() {
    for (library, code) in [
        (
            "diesel",
            "async fn h() { books::table.filter(x).load(&mut c); }",
        ),
        (
            "diesel",
            "async fn h() { diesel::update(books::table).set(x); }",
        ),
        (
            "sea-query",
            "use sea_query::Query; async fn h() { Query::select().from(B::Table); }",
        ),
        (
            "sea-orm",
            "struct Books; async fn h() { Books::find().all(&db); }",
        ),
    ] {
        assert_eq!(open(library, code), [4], "{code}");
        assert!(open("serde", code).is_empty(), "{code}");
    }
}

#[test]
fn the_functions_have_their_lines_and_a_known_name() {
    let handler = "pub async fn list() {\n sqlx::query(crate::ALL);\n}\nfn never() {}";
    let text = "mod books;\nconst ALL: &str = \"SELECT * FROM books\";\nfn r() { Router::new().route(\"/\", get(books::list)).route(\"/x\", get(|| async {\n 1 })); }";
    let texts = [("src/lib.rs", text), ("src/books.rs", handler)];
    let (_, request) = facts_with(&["axum", "sqlx"], &texts);
    let all = request.functions.iter();
    let all: Vec<String> = all
        .map(|own| format!("{} {}-{}", own.name, own.first, own.last))
        .collect();
    assert_eq!(all, ["books::list 1-3", "ALL 2-2", "closure at line 3 3-4"]);
}

#[test]
fn a_constant_of_a_trait_has_the_text_of_each_type() {
    let start = "const SCHEMA: &str = \"CREATE TABLE books (id); CREATE TABLE loans (id);\"; fn r() { Router::new().route(\"/\", get(h)); }
        trait Words { const ALL: &'static str; } struct A; struct B;
        impl Words for A { const ALL: &'static str = \"SELECT 1 FROM books\"; }";
    let two = "impl Words for B { const ALL: &'static str = \"SELECT 2 FROM books, loans\"; }";
    let direct = "async fn h() { ask::<A>(); } fn ask<W: Words>() { sqlx::query(W::ALL); }";
    let through = "trait Db { type W: Words; fn all(&self) { sqlx::query(Self::W::ALL); } } struct P; impl Db for P { type W = A; } async fn h(p: P) { p.all(); }";
    for code in [direct, through] {
        let tables = |text: String| {
            let (_, request) = facts_with(&["axum", "sqlx"], &[("src/lib.rs", &text)]);
            assert!(request.open_queries.is_empty(), "{text}");
            let all = request.tables.iter();
            let mut all: Vec<_> = all.map(|own| (own.table.clone(), own.sure)).collect();
            all.dedup();
            all
        };
        let books = ("books".to_owned(), true);
        assert_eq!(
            tables(format!("{start}{code}")),
            std::slice::from_ref(&books),
            "{code}"
        );
        let loans = ("loans".to_owned(), false);
        assert_eq!(
            tables(format!("{start}{two}{code}")),
            [books, loans],
            "{code}"
        );
    }
}

#[test]
fn a_part_of_a_text_that_the_code_chooses_names_its_tables() {
    let code = "const S: &str = \"CREATE TABLE loans (id);\"; async fn h(new: bool) {\n let sql = format!(\"SELECT 1 FROM books {} WHERE 1\", if new { \"JOIN loans ON 1\" } else { \"\" }); sqlx::query(&sql); }";
    let text = format!("{START}{code}");
    let (_, request) = facts_with(&["axum", "sqlx"], &[("src/lib.rs", &text)]);
    let tables = request.tables.iter().map(|own| own.table.as_str());
    assert_eq!(tables.collect::<Vec<_>>(), ["books", "loans"]);
    assert_eq!(open("sqlx", code), [5]);
}

#[test]
fn the_place_of_a_table_is_in_a_migration_or_in_the_code() {
    let code = "fn r() { Router::new().route(\"/\", get(h)); }\n\
        async fn h() { sqlx::query(\"SELECT 1 FROM books, loans, members\").execute(&pool); }\n\
        const SCHEMA: &str = \"\n  -- Each member.\n  CREATE TABLE members (id);\";\n";
    let (_, request) = facts_with(
        &["axum", "sqlx"],
        &[
            ("src/lib.rs", code),
            (
                "migrations/1.sql",
                "CREATE TABLE books (id);\n\nCREATE TABLE loans (id);\nCREATE TABLE more (id);",
            ),
            (
                "migrations/2.sql",
                "DROP TABLE books;\nCREATE TABLE books (id);",
            ),
            ("tests/fixtures/3.sql", "CREATE TABLE books (id);"),
        ],
    );
    let made = request.tables_made.iter();
    let made: Vec<String> = made
        .flat_map(|own| own.places.iter().map(move |place| (own, place)))
        .map(|(own, place)| format!("{} {}:{}", own.table, place.path, place.line.unwrap_or(0)))
        .collect();
    // Only the tables that a request uses.
    assert_eq!(
        made,
        [
            "books migrations/2.sql:2",
            "loans migrations/1.sql:3",
            "members src/lib.rs:5"
        ]
    );
    let words = request.tables_made[2].words.as_ref().expect("words");
    assert_eq!(words.text, "Each member.");
}

#[test]
fn the_tables_that_a_foreign_key_joins_with_a_used_one_have_a_place_too() {
    let code = "fn r() { Router::new().route(\"/\", get(h)); }
async fn h() { sqlx::query(\"SELECT 1 FROM books\").execute(&pool); }";
    let sql = "CREATE TABLE books (id INT PRIMARY KEY);
CREATE TABLE loans (book_id INT REFERENCES books);
CREATE TABLE notes (loan INT REFERENCES loans);
CREATE TABLE visits (id INT);";
    let files = [("src/lib.rs", code), ("migrations/1.sql", sql)];
    let (_, request) = facts_with(&["axum", "sqlx"], &files);
    let made = request.tables_made.iter().map(|own| own.table.as_str());
    assert_eq!(made.collect::<Vec<_>>(), ["books", "loans", "notes"]);
}
