//! 31d, "Size and speed" (D318): a Laravel app of 1 000 PHP files of about
//! 5 KB (models, services and controllers that name each other, with and
//! without a `use`) has its map in the time of the tests of D318. The goal
//! (at most 1 second for the release build) is measured on the computer of
//! the measures of 19a.

use crate::harness::TestRepo;
use crate::{alone, map_in_time};

/// The path and the text of the file `n`: it names the class of the next
/// file with a `use`, and the class of its own namespace 60 files on with
/// none.
fn php_file(n: usize) -> (String, String) {
    let space = |n: usize| {
        let folder = ["Models", "Services", "Http\\Controllers"][n % 3];
        format!("App\\{folder}\\Area{}", n % 20)
    };
    let next = (n + 1) % 1_000;
    let near = (n + 60) % 1_020;
    let near = if near < 1_000 { near } else { n };
    let methods: String = (0..45)
        .map(|k| {
            format!(
                "    public function step{k}(string $value): string\n    {{\n        return $value . 'a text {k}';\n    }}\n\n"
            )
        })
        .collect();
    let (base, import) = if n.is_multiple_of(3) {
        (
            " extends Model",
            "use Illuminate\\Database\\Eloquent\\Model;\n",
        )
    } else {
        ("", "")
    };
    let text = format!(
        "<?php\n\nnamespace {};\n\nuse {}\\Item{next};\n{import}\n/**\n * The item {n} of the area.\n */\nfinal class Item{n}{base}\n{{\n    public function next(Item{near} $near): Item{next}\n    {{\n        return new Item{next}($near);\n    }}\n\n{methods}}}\n",
        space(n),
        space(next)
    );
    let path = format!("app/{}/Item{n}.php", space(n)[4..].replace('\\', "/"));
    (path, text)
}

#[test]
fn a_thousand_php_files_have_their_map_in_time() {
    let _alone = alone();
    let repo = TestRepo::new();
    repo.write(
        "composer.json",
        r#"{ "name": "acme/large", "type": "project", "require": { "laravel/framework": "^13.0" }, "autoload": { "psr-4": { "App\\": "app/" } } }"#,
    );
    repo.write("artisan", "#!/usr/bin/env php\n<?php\n");
    repo.write(
        "config/database.php",
        "<?php\n\nreturn ['default' => 'mysql'];\n",
    );
    for n in 0..1_000 {
        let (path, text) = php_file(n);
        repo.write(&path, &text);
    }
    repo.commit_all();
    let ran = map_in_time(&repo, "php");
    let count = |word: &str| ran.stdout.matches(word).count();
    assert_eq!(
        count("\"kind\": \"php-file\"") + count("\"kind\":\"php-file\""),
        1_000,
        "each PHP file is a part"
    );
    // Each file names the next one; 980 files name one of their namespace.
    assert_eq!(count("\"class-name\""), 1_000 + 980);
    assert!(ran.stdout.contains("database:mysql"), "the models use it");
}
