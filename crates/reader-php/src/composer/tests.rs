use super::{Composer, one_name};

fn read(path: &str, text: &str) -> Composer {
    Composer::read(path, text.as_bytes()).expect("a composer.json")
}

#[test]
fn the_keys_of_a_composer_json() {
    let composer = read(
        "api/composer.json",
        r#"{
  "name": "acme/desk",
  "description": "Answers the tickets of the customers.",
  "type": "project",
  "bin": ["bin/desk"],
  "require": { "php": ">=8.2", "Symfony/Framework-Bundle": "^8" },
  "require-dev": { "phpunit/phpunit": "^13" },
  "autoload": { "psr-4": { "App\\": "src/", "App\\Admin\\": ["admin", "./lib/admin/"] }, "files": ["src/helpers.php"] },
  "extra": { "public-dir": "web/" }
}"#,
    );
    assert_eq!(composer.name.as_deref(), Some("acme/desk"));
    assert_eq!(composer.description.as_ref().map(|d| d.1), Some(3));
    assert_eq!(composer.kind, "project");
    assert_eq!(composer.bin, ["api/bin/desk"]);
    assert!(composer.names("symfony/framework-bundle"));
    assert!(!composer.names("phpunit/phpunit"));
    assert_eq!(composer.require[1].line, 6);
    assert_eq!(
        composer.autoload.psr4,
        [
            (
                "App\\Admin\\".to_owned(),
                vec!["api/admin".to_owned(), "api/lib/admin".to_owned()]
            ),
            ("App\\".to_owned(), vec!["api/src".to_owned()]),
        ]
    );
    assert_eq!(composer.public_dir.as_deref(), Some("api/web"));
    assert_eq!(read("composer.json", "{}").kind, "library");
    assert_eq!(Composer::read("composer.json", b"{ \"name\": "), None);
}

#[test]
fn the_file_of_a_class() {
    let composer = read(
        "composer.json",
        r#"{"autoload": {
  "psr-4": { "": "any/", "App\\": ["src", "more"], "App\\Admin\\": "admin" },
  "psr-0": { "Old_": "old", "Space\\": "old" }
}}"#,
    );
    let files = [
        "src/Order.php",
        "more/Extra.php",
        "admin/User.php",
        "src/Admin/Only.php",
        "any/X/Y.php",
        "old/Old/Mail/Sender.php",
        "old/Space/A/B.php",
    ];
    let find = |class: &str| {
        composer
            .autoload
            .file_of(class, |path| files.contains(&path))
    };
    for (class, path) in [
        ("App\\Order", Some("src/Order.php")),
        ("App\\Extra", Some("more/Extra.php")),
        ("App\\Admin\\User", Some("admin/User.php")),
        ("App\\Admin\\Only", Some("src/Admin/Only.php")),
        ("X\\Y", Some("any/X/Y.php")),
        ("Old_Mail_Sender", Some("old/Old/Mail/Sender.php")),
        ("Space\\A_B", Some("old/Space/A/B.php")),
        ("App\\order", None),
        ("App\\None", None),
    ] {
        assert_eq!(find(class).as_deref(), path, "{class}");
    }
}

#[test]
fn the_folders_that_composer_loads() {
    let composer = read(
        "composer.json",
        r#"{"autoload": {
  "psr-4": { "App\\": "app/" },
  "classmap": ["addons/*/lib/", "Legacy.php", "old"],
  "exclude-from-classmap": ["old/skip/"],
  "files": ["app/helpers.php"]
}}"#,
    );
    let root = |path: &str| composer.autoload.root_of(path);
    assert_eq!(root("app/Models/Order.php").as_deref(), Some("app"));
    assert_eq!(root("app/helpers.php").as_deref(), Some("app/helpers.php"));
    assert_eq!(root("addons/a/lib/B.php").as_deref(), Some("addons/a/lib"));
    assert_eq!(root("addons/a/src/B.php"), None);
    assert_eq!(root("Legacy.php").as_deref(), Some("Legacy.php"));
    assert_eq!(root("old/A.php").as_deref(), Some("old"));
    assert_eq!(root("old/skip/A.php"), None);
    assert_eq!(root("scripts/a.php"), None);
}

#[test]
fn a_star_is_a_part_of_one_name() {
    assert!(one_name("*", "abc"));
    assert!(one_name("a*c", "abc"));
    assert!(one_name("a*b*c", "a-b-c"));
    assert!(!one_name("a*c", "abd"));
    assert!(!one_name("a*b*c", "ac"));
}
