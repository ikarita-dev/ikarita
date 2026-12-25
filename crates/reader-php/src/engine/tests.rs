use super::{cake, drivers, example, laravel, variant, yaml_variables};
use crate::parse::{Keyed, PhpParser};

fn settings(source: &str) -> Vec<Keyed> {
    PhpParser::new().expect("a parser").code(source).settings
}

#[test]
fn a_word_for_an_engine() {
    for (word, engine) in [
        ("pdo_pgsql", Some("pgsql")),
        ("postgresql", Some("pgsql")),
        ("MariaDB", Some("mysql")),
        ("Cake\\Database\\Driver\\Sqlserver", Some("sqlsrv")),
        ("sqlite3", Some("sqlite")),
        ("s3cret", None),
        ("", None),
    ] {
        assert_eq!(variant(word), engine, "{word}");
    }
}

#[test]
fn the_default_connection_of_laravel() {
    let of = |default: &str| {
        laravel(&settings(&format!(
            "<?php\nreturn [\n 'default' => {default},\n 'connections' => ['main' => ['driver' => 'pgsql'], 'mysql' => ['driver' => 'mysql']],\n];\n"
        )))
    };
    assert_eq!(of("'main'"), (Some(("pgsql", 3)), None));
    assert_eq!(
        of("env('DB_CONNECTION', 'main')"),
        (Some(("pgsql", 3)), Some(3))
    );
    assert_eq!(of("env('DB_CONNECTION')"), (None, Some(3)));
    assert_eq!(of("$x"), (None, None));
}

#[test]
fn the_driver_of_cakephp() {
    let of = |driver: &str| {
        cake(&settings(&format!(
            "<?php\nuse Cake\\Database\\Driver\\Mysql;\nreturn ['Datasources' => ['default' => [\n'driver' => {driver}]]];\n"
        )))
    };
    assert_eq!(of("Mysql::class"), Some(("mysql", 4)));
    assert_eq!(of("'Cake\\Database\\Driver\\Postgres'"), Some(("pgsql", 4)));
    assert_eq!(of("env('DB_DRIVER', 'Sqlite')"), Some(("sqlite", 4)));
    assert_eq!(of("env('DB_DRIVER', Mysql::class)"), Some(("mysql", 4)));
}

#[test]
fn the_example_of_the_environment_gives_only_a_word() {
    assert_eq!(
        example("APP_KEY=secret\n# DB_CONNECTION=sqlite\nDB_CONNECTION=\"pgsql\"\n"),
        Some(("pgsql", 3))
    );
    assert_eq!(
        example("export DATABASE_URL=\"mysql://user:secret@host/db\"\n"),
        Some(("mysql", 1))
    );
    assert_eq!(
        example("DATABASE_URL=secret\nDB_PASSWORD=mysql://x\n"),
        None
    );
    assert_eq!(example("DB_CONNECTION=tenant\n"), None);
}

#[test]
fn the_words_of_a_yaml_file() {
    let text = "dbal:\n  # url: '%env(OLD)%'\n  driver: pdo_pgsql\n  driver: '%env(DRIVER)%'\n  url: '%env(resolve:DATABASE_URL)%' # %env(A-B)%\n";
    assert_eq!(drivers(text), [("pgsql", 3)]);
    assert_eq!(
        yaml_variables(text),
        [("DRIVER".to_owned(), 4), ("DATABASE_URL".to_owned(), 5)]
    );
}
