//! The columns of now (36b).

use crate::TableColumns;
use crate::sql::Schema;

fn columns(texts: &[&str]) -> TableColumns {
    let mut schema = Schema::default();
    for text in texts {
        schema.read_at(text, &|line, _| Some(crate::Place::line("1.sql", line + 1)));
    }
    let own = schema.made("books").expect("a table");
    own.columns.expect("columns")
}

/// Each column with its type, and `?` at the end of an open list.
fn list(texts: &[&str]) -> String {
    let own = columns(texts);
    let all = own.list.iter();
    let all = all.map(|own| format!("{} {}", own.name, own.kind).trim().to_owned());
    let all = all.collect::<Vec<_>>().join(", ");
    format!("{all}{}", if own.is_open { " ?" } else { "" })
}

const BOOKS: &str = "CREATE TABLE books (id INT, title TEXT);";

#[test]
fn the_columns_of_create_table_have_their_types_and_no_rules() {
    let text = "CREATE TABLE IF NOT EXISTS public.books (
        id BIGSERIAL PRIMARY KEY, -- the number, and no comma
        title character varying(200) NOT NULL DEFAULT 'a, b',
        price NUMERIC(10, 2) CHECK (price > 0), /* yen */
        tags text[] NOT NULL DEFAULT '{}',
        lent_at timestamp with time zone,
        state public.book_state DEFAULT 'in'::book_state,
        \"order\" integer GENERATED ALWAYS AS IDENTITY,
        key text,
        CONSTRAINT one_title UNIQUE (title, price),
        PRIMARY KEY (id), UNIQUE (title), FOREIGN KEY (id) REFERENCES a (id),
        CHECK (price > 0), EXCLUDE USING gist (id WITH =)
    );";
    assert_eq!(
        list(&[text]),
        "id BIGSERIAL, title character varying(200), price NUMERIC(10, 2), tags text[], \
         lent_at timestamp with time zone, state public.book_state, order integer, key text"
    );
    let mysql = "CREATE TABLE `books` (`id` int unsigned NOT NULL AUTO_INCREMENT,
        `state` enum('in','out') CHARACTER SET utf8 DEFAULT 'in', `key` varchar(20),
        index varchar(9), PRIMARY KEY (`id`), KEY `by_state` (`state`), KEY (state),
        UNIQUE KEY `one` (`key`), FULLTEXT KEY words (`key`), INDEX x USING BTREE (id)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8;";
    assert_eq!(
        list(&[mysql]),
        "id int unsigned, state enum('in','out'), key varchar(20), index varchar(9)"
    );
    assert_eq!(
        list(&["CREATE TABLE books (id, title NOT NULL)"]),
        "id, title"
    );
}

#[test]
fn each_later_statement_changes_the_columns() {
    let after = |text: &str| list(&[BOOKS, text]);
    let same = "id INT, title TEXT";
    for (text, own) in [
        (
            "ADD COLUMN a INT NOT NULL, ADD b TEXT",
            "id INT, title TEXT, a INT, b TEXT",
        ),
        ("ADD COLUMN IF NOT EXISTS title VARCHAR(9)", same),
        (
            "ADD (a INT, b NUMERIC(1, 2))",
            "id INT, title TEXT, a INT, b NUMERIC(1, 2)",
        ),
        (
            "ADD CONSTRAINT x CHECK (id > 0), ADD UNIQUE (id), ADD INDEX y (id)",
            same,
        ),
        ("DROP COLUMN title CASCADE", "id INT"),
        ("DROP TITLE, DROP COLUMN IF EXISTS a", "id INT"),
        (
            "DROP CONSTRAINT IF EXISTS x, DROP PRIMARY KEY, DROP INDEX y",
            same,
        ),
        ("RENAME COLUMN title TO name", "id INT, name TEXT"),
        ("RENAME title TO \"Name\"", "id INT, Name TEXT"),
        ("RENAME CONSTRAINT a TO b", same),
        (
            "ALTER COLUMN id TYPE BIGINT USING id::bigint",
            "id BIGINT, title TEXT",
        ),
        ("ALTER id SET DATA TYPE BIGINT", "id BIGINT, title TEXT"),
        ("ALTER COLUMN id SET NOT NULL, ALTER id DROP DEFAULT", same),
        ("MODIFY COLUMN id BIGINT NOT NULL", "id BIGINT, title TEXT"),
        (
            "CHANGE title name VARCHAR(9) NOT NULL",
            "id INT, name VARCHAR(9)",
        ),
        ("ENABLE ROW LEVEL SECURITY", same),
        ("OWNER TO library", same),
    ] {
        assert_eq!(
            after(&format!("ALTER TABLE ONLY books {text};")),
            own,
            "{text}"
        );
    }
}

#[test]
fn a_statement_that_cannot_be_read_makes_the_list_open() {
    for text in [
        "ALTER TABLE books INHERIT things;",
        "ALTER TABLE books DROP COLUMN pages;",
        "ALTER TABLE books RENAME pages TO leaves;",
        "ALTER TABLE books ADD COLUMN title INT;",
        "DO $$ BEGIN IF 1 = 1 THEN ALTER TABLE books DROP COLUMN title; END IF; END $$;",
        "DO $do$ BEGIN EXECUTE 'ALTER TABLE books DROP title'; END $do$;",
        "CREATE TABLE IF NOT EXISTS books (id INT);",
        &format!("ALTER TABLE books ADD COLUMN {} INT;", crate::HOLE),
    ] {
        assert!(columns(&[BOOKS, text]).is_open, "{text}");
    }
    for text in [
        "CREATE TABLE books AS SELECT * FROM a;",
        "CREATE TABLE books (LIKE a INCLUDING ALL);",
        "CREATE TABLE books (id INT) INHERITS (a);",
        "CREATE TABLE books PARTITION OF a FOR VALUES IN (1);",
        "CREATE TABLE books (id INT, title",
    ] {
        assert!(columns(&[text]).is_open, "{text}");
    }
    for text in [
        "DO $$ BEGIN ALTER TABLE books ALTER COLUMN id SET NOT NULL; END $$;",
        "DO $$ BEGIN EXECUTE format('ALTER TABLE %I DROP CONSTRAINT %I', a, b); END $$;",
        "DO $$ BEGIN EXECUTE 'ALTER TABLE loans DROP COLUMN title'; END $$;",
        "COMMENT ON COLUMN books.title IS 'See ALTER TABLE loans DROP COLUMN x.';",
    ] {
        assert_eq!(list(&[BOOKS, text]), "id INT, title TEXT", "{text}");
    }
    let any = "DO $$ BEGIN EXECUTE format('ALTER TABLE %I.%I ADD COLUMN a INT', a, b); END $$;";
    assert!(columns(&[BOOKS, any]).is_open);
    // The same statement two times, and code in dollars before the table.
    assert!(!columns(&[BOOKS, BOOKS]).is_open);
    assert!(!columns(&["DO $$ BEGIN END $$;", BOOKS]).is_open);
}

#[test]
fn a_table_that_takes_the_place_of_another_one_has_its_columns() {
    let texts = [
        BOOKS,
        "CREATE TABLE new_books (id INT, name TEXT); DROP TABLE a, books;",
        "ALTER TABLE new_books RENAME TO books; ALTER TABLE books ADD pages INT;",
    ];
    assert_eq!(list(&texts), "id INT, name TEXT, pages INT");
}

#[test]
fn the_query_has_the_names_as_the_code_writes_them() {
    let text = "CREATE TABLE shop.volumes (id INT, \"order\" INT, `Key` INT);
        ALTER TABLE shop.volumes RENAME TO books;";
    assert_eq!(
        columns(&[text]).query().as_deref(),
        Some("SELECT id, \"order\", `Key`\nFROM shop.books\nLIMIT 20;")
    );
    assert_eq!(columns(&["CREATE TABLE books AS SELECT 1"]).query(), None);
    // PostgreSQL writes `userId` with no quotes as `userid`.
    let query = |text: &str| columns(&[text]).query();
    assert_eq!(
        query("CREATE TABLE books (userId INT, \"userName\" TEXT, current_date TEXT)").as_deref(),
        Some("SELECT userId, \"userName\", \"current_date\"\nFROM books\nLIMIT 20;")
    );
}

#[test]
fn a_hostile_name_never_makes_more_than_one_select() {
    for text in [
        "CREATE TABLE books (id INT, `a; DROP TABLE loans; --` INT)",
        "CREATE TABLE books (id INT, \"a\nb\" INT)",
        "CREATE TABLE shop /*! ; DROP TABLE loans; */ . books (id INT)",
        "CREATE TABLE books (id INT, [a -- b] INT)",
    ] {
        assert_eq!(columns(&[text]).query(), None, "{text}");
    }
}
