//! How a call is followed, and the tables (33d).

use super::{facts_of, reached};

/// The schema and the route of each case.
const START: &str = r#"
const SCHEMA: &str = "CREATE TABLE books (id); CREATE TABLE loans (id);";
struct Store;
impl Store {
    fn new() -> Self { Store }
    fn books(&self) { q("SELECT * FROM books"); }
    fn lend(&self) { q("INSERT INTO loans VALUES (1)"); }
}
fn r() { Router::new().route("/", get(h)); }
"#;

fn of(code: &str) -> Vec<String> {
    let mut found = reached(&format!("{START}{code}"));
    found.retain(|line| line != "> Store::new");
    found
}

const BOOKS: [&str; 2] = ["> Store::books", "r books"];

#[test]
fn a_method_is_found_by_the_type_of_its_value() {
    for code in [
        "async fn h(State(s): State<Arc<Store>>) { s.books(); }",
        "async fn h(p: Parts) { let Ok(Extension(s)) = Extension::<Arc<Store>>::from_request_parts(&mut p, &()).await else { return }; s.books(); }",
        "async fn h(mut p: Parts) { let s = p.extract::<Store>().await?; s.books(); }",
        "trait Shelf { fn all(&self); } async fn h(s: Store) { <Store as Other<S>>::books(&s); }",
        "enum Kind { No, One(u32, Store) } async fn h(k: Kind) { match k { Kind::One(_, s) => s.books(), _ => {} } }",
        "enum Kind { One { store: Store } } async fn h(k: Kind) { let Kind::One { store } = k; store.books(); }",
        "struct App { store: Store } async fn h(s: State<App>) { let b = &s.0.store; b.books(); }",
        "async fn h(s: &Store) { let t = s.clone(); t.books(); }",
        "async fn h() { Store::new().books(); }",
        "async fn h() { let s: Store = todo!(); s.books(); }",
        "struct App { store: Option<Store> } async fn h(State(a): State<App>) { if let Some(s) = &a.store { s.books(); } }",
        "struct App { store: Store } async fn h(State(App { store }): State<App>) { store.books() }",
        "type Own = Arc<Store>; async fn h(State(s): State<Own>) { s.books(); }",
        "async fn h(all: Vec<Store>) { for s in all.iter() { s.books(); } }",
        "async fn h(all: Vec<Store>) { all.iter().map(|s| s.books()).collect() }",
        "async fn h(s: Result<Store, E>) { match s { Ok(s) => s.books(), Err(e) => e.books() } }",
        "async fn h(s: Store) { tokio::join!(s.books(), async {}); }",
    ] {
        assert_eq!(of(code), BOOKS, "{code}");
    }
}

#[test]
fn a_tuple_gives_each_place_its_type() {
    let code = "fn two() -> Result<(u32, Store), E> { todo() } async fn h() { let (n, s) = two()?; s.books(); n.books(); }";
    assert_eq!(of(code), ["> Store::books", "> two", "r books"]);
}

#[test]
fn a_name_alone_is_never_a_step() {
    assert!(of("async fn h(x: Other) { x.books(); y().lend(); }").is_empty());
}

#[test]
fn a_trait_with_one_implementation_is_sure_and_with_two_is_not() {
    let one = "trait Shelf { fn all(&self); } impl Shelf for Store { fn all(&self) { self.books() } } async fn h(State(s): State<Arc<dyn Shelf>>) { s.all(); }";
    assert_eq!(of(one), ["> Store::all", "> Store::books", "r books"]);
    let two = format!("{one} struct B; impl Shelf for B {{ fn all(&self) {{}} }}");
    assert_eq!(
        of(&two),
        ["> Store::books", "> ~B::all", "> ~Store::all", "r books"]
    );
    let bound = one.replace("h(State(s): State<Arc<dyn Shelf>>)", "h<S: Shelf>(s: S)");
    assert_eq!(of(&bound), of(one));
}

#[test]
fn a_function_that_a_trait_writes_itself() {
    let code = "trait Shelf { fn all(&self) { q(\"SELECT 1 FROM loans\") } } impl Shelf for Store {} async fn h(s: Store) { s.all(); }";
    assert_eq!(of(code), ["> Shelf::all", "r loans"]);
}

#[test]
fn an_extractor_and_a_reply_of_the_app() {
    let code = "struct User; impl FromRequestParts<S> for User { async fn from_request_parts() { Store::new().books() } } struct Page; impl IntoResponse for Page { fn into_response(self) {} } async fn h(_: User) -> Page { Page }";
    assert_eq!(
        of(code),
        [
            "> Page::into_response",
            "> Store::books",
            "> User::from_request_parts",
            "r books",
        ]
    );
}

#[test]
fn a_macro_gives_its_text_and_its_calls() {
    let code = "macro_rules! add { ($a:expr) => { q(\"DELETE FROM loans\").go($crate::log($a)) }; } fn log() {} async fn h() { add!(1); }";
    assert_eq!(of(code), ["> log", "w loans"]);
}

#[test]
fn a_text_for_a_person_is_not_sql() {
    let code = "async fn h() { info!(\"insert into books\"); x.context(\"delete from loans\"); println!(\"select from books\"); }";
    assert!(of(code).is_empty());
}

#[test]
fn a_text_of_constants_and_a_sum() {
    let code = "const HEAD: &str = \"SELECT id FROM books\"; async fn h() { q(&format!(\"{HEAD} WHERE 1\")); q(\"UPDATE loans\".to_owned() + \" SET x = 1\"); }";
    assert_eq!(of(code), ["r books", "w loans"]);
}

#[test]
fn a_table_that_no_statement_makes_is_no_table() {
    assert!(of("async fn h() { q(\"SELECT * FROM other\"); }").is_empty());
}

#[test]
fn with_no_create_table_the_names_of_complete_statements_are_approximate() {
    let text = "fn r() { Router::new().route(\"/\", get(h)); } async fn h() { q(\"SELECT * FROM books\"); q(\"from loans\"); }";
    assert_eq!(reached(text), ["r ~books"]);
}

#[test]
fn the_files_of_the_migrations_make_the_tables_and_the_ones_that_undo_them_do_not() {
    let code = "fn r() { Router::new().route(\"/\", get(h)); } async fn h() { q(\"SELECT 1 FROM books, loans, fines, users\"); }";
    let (_, request) = facts_of(&[
        ("migrations/1/down.sql", "DROP TABLE books;"),
        ("migrations/1/up.sql", "CREATE TABLE books (id int);"),
        ("migrations/2.down.sql", "DROP TABLE loans;"),
        (
            "migrations/2.up.sql",
            "create table if not exists app.loans (id int);",
        ),
        (
            "migrations/3.sql",
            "CREATE TABLE fines (id int); DROP TABLE fines;",
        ),
        ("src/lib.rs", code),
        ("tests/fixture.sql", "CREATE TABLE users (id int);"),
    ]);
    let tables: Vec<_> = request
        .tables
        .iter()
        .map(|own| own.table.as_str())
        .collect();
    assert_eq!(tables, ["books", "loans"]);
}

#[test]
fn a_table_whose_name_is_not_fixed_gives_an_entry() {
    let code = "async fn h(t: String) { q(format!(\"SELECT * FROM {t}\")); }";
    let (_, request) = facts_of(&[("src/lib.rs", &format!("{START}{code}"))]);
    assert!(request.tables.is_empty());
    assert_eq!(request.entries.len(), 1);
    assert_eq!(request.entries[0].text, super::OPEN_TABLE);
}

#[test]
fn imports_that_go_in_a_circle_end() {
    let (_, request) = facts_of(&[
        (
            "src/lib.rs",
            "mod a;\nmod b;\nuse a::*;\nfn r() { Router::new().route(\"/\", get(h)); }",
        ),
        ("src/a.rs", "pub use crate::b::*;\npub use crate::b::x;"),
        (
            "src/b.rs",
            "pub use crate::a::*;\npub use crate::a::x;\npub async fn h() {}",
        ),
    ]);
    let to = request.starts[0].to.as_ref().expect("the handler");
    assert_eq!(to.path, "src/b.rs");
}
