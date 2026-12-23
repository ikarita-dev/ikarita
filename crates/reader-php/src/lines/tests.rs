use ikarita_model::{Facts, UsesTarget};

use crate::child::PhpFiles;
use crate::{facts, run};

fn facts_of(files: &[(&str, &str)]) -> Facts {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let mut memory = PhpFiles::in_memory(files);
    let found = run::run(&repo, &mut memory).expect("a run");
    facts::facts(&repo, &found, &mut memory).expect("the facts")
}

/// The lines of a repository: `from > to (fact name) line`.
fn lines(files: &[(&str, &str)]) -> Vec<String> {
    let short = |name: &str| name.split_once(':').map_or("", |(_, path)| path).to_owned();
    facts_of(files)
        .uses
        .iter()
        .map(|uses| {
            let UsesTarget::Part(to) = &uses.target else {
                return "a shared name".to_owned();
            };
            format!(
                "{} > {} ({}{}) {}",
                short(uses.from.as_str()),
                short(to.as_str()),
                uses.fact.as_str(),
                uses.name
                    .as_ref()
                    .map_or(String::new(), |n| format!(" {n}")),
                uses.place.line.unwrap_or(0)
            )
        })
        .collect()
}

const PSR4: &str = r#"{"autoload": {"psr-4": {"A\\": "src/"}}}"#;

#[test]
fn a_class_name_with_a_use_and_one_of_the_same_namespace() {
    assert_eq!(
        lines(&[
            ("composer.json", PSR4),
            (
                "src/Shop.php",
                "<?php\nnamespace A;\nuse A\\Sub\\Tax;\nclass Shop { function a(Tax $t): Order { return new Order; } }\n",
            ),
            ("src/Order.php", "<?php\nnamespace A;\nclass Order {}\n"),
            (
                "src/Sub/Tax.php",
                "<?php\nnamespace A\\Sub;\nclass Tax { public Order $o; public \\A\\Gone $g; }\n"
            ),
        ]),
        [
            "src/Shop.php > src/Order.php (class-name A\\Order) 4",
            "src/Shop.php > src/Sub/Tax.php (class-name A\\Sub\\Tax) 3",
        ]
    );
}

#[test]
fn a_class_that_two_files_declare_gives_no_line() {
    let map = r#"{"autoload": {"classmap": ["old/"]}}"#;
    let use_both = "<?php\nnew One; new Two;\n";
    assert_eq!(
        lines(&[
            ("composer.json", map),
            ("old/a.php", use_both),
            ("old/b.php", "<?php\nclass One {}\nclass Two {}\n"),
            ("old/c.php", "<?php\nclass Two {}\n"),
        ]),
        ["old/a.php > old/b.php (class-name One) 2"]
    );
}

#[test]
fn a_file_that_the_map_leaves_out_gives_no_line() {
    let map = r#"{"autoload": {"psr-4": {"A\\": "src/", "A\\Tests\\": "src/Tests/"}}}"#;
    assert_eq!(
        lines(&[
            ("composer.json", map),
            ("src/B.php", "<?php\nnamespace A;\nnew Tests\\Fake;\n"),
            (
                "src/Tests/Fake.php",
                "<?php\nnamespace A\\Tests;\nclass Fake {}\n"
            ),
        ]),
        Vec::<String>::new()
    );
}

#[test]
fn the_base_controller_gives_a_fact_and_no_line() {
    let app = r#"{"type": "project", "require": {"laravel/framework": "13"}, "autoload": {"psr-4": {"App\\": "app/"}}}"#;
    let base = "<?php\nnamespace App\\Http\\Controllers;\nabstract class Controller {}\n";
    let plain = "<?php\nnamespace App\\Http\\Controllers\\Admin;\nuse App\\Http\\Controllers\\Controller;\nclass A extends Controller {}\n";
    let used = "<?php\nnamespace App\\Http\\Controllers;\nclass B extends Controller { function c() { return Controller::class; } }\n";
    let files = [
        ("artisan", ""),
        ("composer.json", app),
        ("app/Http/Controllers/Controller.php", base),
        ("app/Http/Controllers/Admin/A.php", plain),
        ("app/Http/Controllers/B.php", used),
        (
            "app/Facade.php",
            "<?php\nuse Facades\\App\\Http\\Controllers\\B;\nB::c();\n",
        ),
    ];
    assert_eq!(
        lines(&files),
        [
            "app/Facade.php > app/Http/Controllers/B.php (class-name App\\Http\\Controllers\\B) 2",
            "app/Http/Controllers/B.php > app/Http/Controllers/Controller.php (class-name App\\Http\\Controllers\\Controller) 3",
        ]
    );
    let facts = facts_of(&files);
    let part = facts
        .parts
        .iter()
        .find(|part| part.label == "A.php")
        .expect("the controller");
    assert_eq!(part.facts[0].value, "Controller");
}

#[test]
fn functions_and_require_lines() {
    assert_eq!(
        lines(&[
            (
                "index.php",
                "<?php\nrequire __DIR__ . '/lib/a.php';\ninclude 'lib/b.php';\nprice(1);\nstrlen('x');\ntwice();\n",
            ),
            (
                "lib/a.php",
                "<?php\nfunction price() {}\nfunction twice() {}\n"
            ),
            ("lib/b.php", "<?php\nfunction twice() {}\n"),
        ]),
        [
            "index.php > lib/a.php (import) 2",
            "index.php > lib/a.php (constant function price) 4",
            "index.php > lib/b.php (constant require lib/b.php) 3",
        ]
    );
}

#[test]
fn a_package_of_the_repository_with_its_own_packages() {
    let app = r#"{
"type": "project",
"require": {"acme/one": "*"},
"autoload": {"psr-4": {"App\\": "src/"}}}"#;
    let one = r#"{"name": "acme/one", "require": {"acme/two": "*"}, "autoload": {"psr-4": {"One\\": ""}}}"#;
    let two = r#"{"name": "acme/two", "autoload": {"psr-4": {"Two\\": "src"}}}"#;
    assert_eq!(
        lines(&[
            ("app/composer.json", app),
            (
                "app/src/A.php",
                "<?php\nnamespace App;\nnew \\One\\B; new \\Two\\C;\n"
            ),
            ("one/composer.json", one),
            ("one/B.php", "<?php\nnamespace One;\nclass B {}\n"),
            ("two/composer.json", two),
            (
                "two/src/C.php",
                "<?php\nnamespace Two;\nclass C { public \\App\\A $a; }\n"
            ),
        ]),
        [
            "app > one (package-dependency) 3",
            "one > two (package-dependency) 1",
            "app/src/A.php > one/B.php (class-name One\\B) 3",
            "app/src/A.php > two/src/C.php (class-name Two\\C) 3",
        ]
    );
}

#[test]
fn a_file_that_a_require_does_not_find_has_an_entry() {
    let facts = facts_of(&[(
        "index.php",
        "<?php\nrequire __DIR__ . '/gone.php';\nrequire __DIR__ . '/vendor/autoload.php';\nrequire 'other.php';\nrequire $x;\n",
    )]);
    let entries: Vec<(&str, Option<u32>)> = facts
        .not_looked_for
        .iter()
        .filter(|entry| entry.place.is_some())
        .map(|entry| {
            (
                entry.text.as_str(),
                entry.place.as_ref().and_then(|p| p.line),
            )
        })
        .collect();
    assert_eq!(
        entries,
        [
            (
                "requires of a file that the repository does not hold",
                Some(2)
            ),
            ("requires whose path is not a fixed text", Some(5)),
        ]
    );
}
