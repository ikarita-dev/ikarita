use super::*;

/// `books 1.php:4` for each place, with the words of the author.
fn of(files: &[(&str, &str)]) -> Vec<String> {
    let repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    let made = tables_made(&repo, &PhpFiles::in_memory(files));
    let line = |own: &TableMade| {
        let places = own.places.iter();
        let places: Vec<String> = places
            .map(|own| format!("{}:{}", file_name(&own.path), own.line.unwrap_or(0)))
            .collect();
        let words = own.words.iter().map(|own| format!(" = {}", own.text));
        format!(
            "{} {}{}",
            own.table,
            places.join(" "),
            words.collect::<String>()
        )
    };
    made.iter().map(line).collect()
}

/// The up part of a migration of Laravel; its first line is line 3.
fn laravel(up: &str) -> String {
    format!(
        "<?php\nreturn new class extends Migration {{ public function up(): void {{\n{up}\n}}\npublic function down(): void {{\nSchema::dropIfExists('books');\nSchema::create('undone', function ($t) {{}});\n}} }};\n"
    )
}

#[test]
fn the_migrations_of_laravel() {
    let one = laravel(
        "// The books of the library.\nSchema::create('books', function (Blueprint $table) {\n $table->id()->comment('no words of the table');\n});\nSchema::connection('x')->create('loans', function (Blueprint $table) {\n $table->comment('Who has a book');\n});\nSchema::create('gone', fn ($t) => $t->id());\nSchema::create($name, fn ($t) => 1);\nSchema::create('a_' . $name, fn ($t) => 1);",
    );
    let two = laravel(
        "Schema::drop('gone');\nSchema::rename('loans', 'lendings');\nDB::statement(\"\n CREATE TABLE raw (id int)\");",
    );
    let files = [
        ("database/migrations/2020_b.php", two.as_str()),
        ("database/migrations/2019_a.php", one.as_str()),
        ("tests/migrations/2021_a.php", one.as_str()),
        ("app/Other.php", one.as_str()),
    ];
    assert_eq!(
        of(&files),
        [
            "books 2019_a.php:4 = The books of the library.",
            "lendings 2019_a.php:7 = Who has a book",
            "raw 2020_b.php:6",
        ]
    );
    // Made again: the last one.
    let again = laravel("Schema::dropIfExists('books');\nSchema::create('books', fn ($t) => 1);");
    let files = [
        ("database/migrations/1.php", one.as_str()),
        ("database/migrations/2.php", again.as_str()),
    ];
    assert_eq!(of(&files)[0], "books 2.php:4");
}

#[test]
fn the_migrations_of_cakephp() {
    let text = "<?php\nclass A extends AbstractMigration {\n public function change() {\n  $table = $this->table('books', ['id' => false, 'comment' => 'Each book']);\n  $table->addColumn('a', 'string', ['comment' => 'no']);\n  $table->create();\n  $this\n   ->table('loans')\n   ->addColumn('b')\n   ->create();\n  $this->table('members')->addColumn('c')->update();\n  $this->table('old')->create();\n  $this->table('old')->rename('new_name')->update();\n  $this->table('saved')->save();\n  $table = $this->table($name);\n  $table->create();\n  $this->execute(<<<SQL\n   CREATE TABLE raw (id int);\n  SQL);\n }\n public function down() { $this->table('books')->drop()->save(); }\n}\n";
    assert_eq!(
        of(&[("config/Migrations/20200101_A.php", text)]),
        [
            "books 20200101_A.php:4 = Each book",
            "loans 20200101_A.php:8",
            "new_name 20200101_A.php:12",
            "raw 20200101_A.php:18",
        ]
    );
}

#[test]
fn a_dump_and_a_migration_are_two_places() {
    let own = laravel("Schema::create('books', fn ($t) => 1);");
    let files = [
        (
            "database/schema/mysql-schema.sql",
            "CREATE TABLE `books` (id int);",
        ),
        ("database/migrations/1.php", own.as_str()),
    ];
    assert_eq!(of(&files), ["books mysql-schema.sql:1 1.php:3"]);
}

#[test]
fn a_file_that_ends_early_gives_no_panic() {
    for text in [
        "<?php '",
        "<?php \"a\\",
        "<?php /*",
        "<?php <<<SQL\n a",
        "<?php Schema::create('a'",
        "<?php #é",
        "<?php é$ü->",
        "<?php $this->table('a')->create",
    ] {
        of(&[("migrations/1.php", text)]);
    }
}
