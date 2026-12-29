use std::collections::BTreeMap;

use super::{Made, makes_tables_elsewhere, missing_entries, not_made, sure_tables};
use crate::{HOLE, Place};

fn sure(text: &str) -> Vec<String> {
    sure_tables(text).into_iter().collect()
}

#[test]
fn a_complete_query_names_its_tables() {
    for (text, tables) in [
        ("SELECT name FROM visits", vec!["visits"]),
        ("select id from Visits where id = $1", vec!["visits"]),
        (
            "SELECT v.id FROM public.visits v JOIN beds AS b ON b.id = v.bed",
            vec!["beds", "visits"],
        ),
        ("INSERT INTO visits (id) VALUES ($1)", vec!["visits"]),
        ("UPDATE visits SET done = true", vec!["visits"]),
        ("DELETE FROM visits", vec!["visits"]),
        ("UPDATE v SET a = 1 FROM visits v", vec!["visits"]),
        ("DELETE v FROM visits v WHERE v.id = 1", vec!["visits"]),
        ("SELECT 1 FROM beds b, visits v", vec!["beds", "visits"]),
        (
            "INSERT INTO visits (id) SELECT id FROM beds ON CONFLICT DO NOTHING",
            vec!["beds", "visits"],
        ),
        (
            "SELECT (SELECT count(*) FROM visits) AS n FROM beds",
            vec!["beds", "visits"],
        ),
        (
            "WITH recent AS (SELECT * FROM visits) SELECT * FROM recent",
            vec!["visits"],
        ),
    ] {
        assert_eq!(sure(text), tables, "{text}");
    }
}

#[test]
fn what_is_no_table_of_the_app_gives_nothing() {
    let open = format!("SELECT * FROM visits WHERE {HOLE}");
    for text in [
        "SELECT extract(epoch FROM made_at)",
        "SELECT substring(title FROM 1), trim(both FROM title)",
        "SELECT * FROM generate_series(1, 9)",
        "SELECT * FROM unnest($1::text[]) AS own",
        "SELECT * FROM json_each($1)",
        "SELECT * FROM (SELECT 1) AS recent",
        "SELECT 1 FROM (SELECT 1) a, generate_series(1, $1)",
        "SELECT 1 FROM (SELECT 1) a CROSS JOIN LATERAL json_each(a.b) c",
        "SELECT last_value FROM visits_id_seq",
        "SELECT * INTO recent FROM (SELECT 1) a",
        "SELECT 1 FROM pg_catalog.pg_class",
        "SELECT COUNT(*) FROM information_schema.tables",
        "SELECT COUNT(*) FROM \"information_schema\".\"tables\"",
        "SELECT 1 FROM other_app.visits",
        "SELECT 1 FROM pg_stat_activity WHERE true",
        "SELECT name FROM sqlite_master",
        "SELECT version FROM _sqlx_migrations",
        "SELECT version FROM schema_migrations",
        "SELECT version_id FROM goose_db_version",
        "SELECT 1 FROM dual",
        "Select a file from the list",
        "Delete from the cart",
        "Select one from many (see the guide)",
        "update a raw app from its sources, compiling them on a worker (which runs it)",
        "Update beds (all) from visits",
        "update your settings",
        "FROM visits WHERE id = $1",
        "SELECT a IS DISTINCT FROM b",
        open.as_str(),
    ] {
        assert_eq!(sure(text), Vec::<String>::new(), "{text}");
    }
}

#[test]
fn each_name_that_a_text_can_make_is_known() {
    let mut made = Made::default();
    for text in [
        "CREATE OR REPLACE VIEW open_visits AS SELECT 1",
        "CREATE MATERIALIZED VIEW IF NOT EXISTS totals AS SELECT 1",
        "CREATE FUNCTION next_visit() RETURNS int",
        "ALTER TABLE beds RENAME TO plots",
        "static ALL: &[&str] = &[\"\nCREATE table review_beds (\", \"CREATE TABLE IF NOT EXISTS shop.lists (\"];",
        r#"db.Exec("create table if not exists\n\tnotes (id int)")"#,
        "CREATE TEMP TABLE \"recent\" (id INT)",
    ] {
        made.read(text);
    }
    for name in [
        "open_visits",
        "totals",
        "next_visit",
        "plots",
        "review_beds",
        "lists",
        "notes",
        "recent",
    ] {
        assert!(made.names.contains(name), "{name}: {made:?}");
    }
    assert!(!made.is_open);
    made.read("CREATE INDEX visits_bed ON visits (bed); fn create_visits() {}");
    assert!(!made.names.contains("visits"));
}

#[test]
fn a_table_with_an_open_name_is_known() {
    for text in [
        "format!(\"CREATE TABLE {name} (id INT)\")",
        "fmt.Sprintf(\"CREATE TABLE IF NOT EXISTS %s (id INT)\", name)",
        "\"CREATE TABLE \" + name",
        "sql.push_str(\"CREATE TABLE IF NOT EXISTS \"); sql.push_str(name)",
        "f\"CREATE TABLE `{name}` (id INT)\"",
        "format!(\"CREATE TABLE shop_{name} (id INT)\")",
        "db.AutoMigrate(&Visit{})",
        "manager.create_table(own)",
    ] {
        let mut made = Made::default();
        made.read(text);
        assert!(made.is_open, "{text}");
    }
}

#[test]
fn a_table_that_any_file_makes_has_no_line() {
    let line = |files: &[(&str, &str)]| {
        let tables = BTreeMap::from([("visits".to_owned(), Place::line("src/a.rs", 3))]);
        let read = |path: &str| {
            let own = files.iter().find(|own| own.0 == path);
            own.map(|own| own.1.to_owned())
        };
        let paths = files.iter().map(|own| own.0);
        not_made(tables, "Cargo.toml", paths, &read).len()
    };
    assert_eq!(line(&[("a.sql", "CREATE TABLE beds (id INT)")]), 1);
    assert_eq!(
        line(&[("setup.sh", "psql -c 'CREATE TABLE visits (id INT)'")]),
        0
    );
    assert_eq!(
        line(&[("tests/a.rs", "\"CREATE TABLE visits (id INT)\"")]),
        0
    );
    assert_eq!(line(&[("api/go.mod", "module api")]), 0);
    assert_eq!(line(&[("dump.sql.gz", "")]), 0);
    assert_eq!(line(&[("db/query.sql.go", "package db")]), 1);
    let comment = "// `beds` has a `CREATE TABLE`. Run CREATE TABLE (see the guide).";
    assert_eq!(line(&[("src/b.rs", comment)]), 1);
}

#[test]
fn another_way_to_make_tables_is_known() {
    for path in [
        "app/schema.prisma",
        "db/schema.rb",
        "migration/src/m1_visits.rs",
        "internal/migrations/1_visits.go",
        "web/drizzle/index.ts",
        "api/composer.json",
        "go.mod",
    ] {
        assert!(makes_tables_elsewhere(path, "Cargo.toml"), "{path}");
    }
    for path in [
        "migrations/1_visits.sql",
        "Cargo.toml",
        "src/visits.rs",
        "web/package.json",
    ] {
        assert!(!makes_tables_elsewhere(path, "Cargo.toml"), "{path}");
    }
}

#[test]
fn more_than_ten_tables_have_one_line_with_their_number() {
    let place = Place::line("src/a.rs", 3);
    let of = |count: usize| {
        let tables: BTreeMap<_, _> = (0..count)
            .map(|at| (format!("t{at:02}"), place.clone()))
            .collect();
        missing_entries(&tables)
    };
    assert_eq!(of(10).len(), 10);
    let all = of(12);
    assert_eq!(
        all[0].text,
        "the table t00, which no CREATE TABLE of the repository makes"
    );
    assert_eq!(all[0].place, Some(place.clone()));
    assert_eq!(
        (all.len(), all[10].text.as_str(), &all[10].place),
        (
            11,
            "2 more tables that no CREATE TABLE of the repository makes",
            &None
        )
    );
    assert!(of(11)[10].text.starts_with("1 more table that"));
}

#[test]
fn a_file_that_cannot_be_read_can_make_the_table() {
    let line = |path: &str| {
        let tables = BTreeMap::from([("visits".to_owned(), Place::line("src/a.rs", 3))]);
        not_made(tables, "Cargo.toml", [path].into_iter(), &|_| None).len()
    };
    assert_eq!(
        (line("dump.sql"), line("src/own.rs"), line("a.png")),
        (0, 0, 1)
    );
}
