use super::{Source, find};
use crate::child::PhpFiles;
use crate::word::words;

/// The Apps of a repository in memory: `folder word`.
fn apps(files: &[(&str, &str)]) -> Vec<String> {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let found = find(&repo, &PhpFiles::in_memory(files)).expect("the Apps");
    (0..found.list.len())
        .map(|at| format!("{} {}", found.list[at].folder, words(&found, at).word))
        .collect()
}

const LARAVEL: &str = r#"{"type": "project", "require": {"laravel/framework": "^13.0"}, "autoload": {"psr-4": {"App\\": "app/"}}}"#;
const SYMFONY: &str = r#"{"type": "project", "require": {"symfony/framework-bundle": "^8"}, "autoload": {"psr-4": {"App\\": "src/"}}}"#;
const CAKE: &str = r#"{"type": "project", "require": {"cakephp/cakephp": "5.4.*"}, "autoload": {"psr-4": {"App\\": "src/"}}}"#;

#[test]
fn a_framework_needs_its_package_and_a_second_sign() {
    assert_eq!(
        apps(&[
            ("api/composer.json", SYMFONY),
            ("api/src/Kernel.php", ""),
            ("shop/artisan", ""),
            ("shop/composer.json", LARAVEL),
            ("books/composer.json", CAKE),
            ("books/src/Application.php", ""),
        ]),
        ["api Symfony app", "books CakePHP app", "shop Laravel app"]
    );
    let package =
        r#"{"require": {"laravel/framework": "*"}, "autoload": {"psr-4": {"A\\": "src/"}}}"#;
    assert_eq!(apps(&[("composer.json", package)]), [". Composer package"]);
}

#[test]
fn the_words_of_a_package_and_of_a_program() {
    let with = |rest: &str| format!(r#"{{"autoload": {{"psr-4": {{"A\\": "src"}}}}{rest}}}"#);
    let (bundle, plugin, program) = (
        with(r#", "type": "symfony-bundle""#),
        with(r#", "type": "cakephp-plugin""#),
        with(r#", "bin": "bin/a""#),
    );
    let (slim, project) = (
        r#"{"type": "project", "require": {"slim/slim": "4"}}"#,
        r#"{"type": "project"}"#,
    );
    assert_eq!(
        apps(&[
            ("a/composer.json", &bundle),
            ("b/composer.json", &plugin),
            ("c/composer.json", &program),
            ("d/composer.json", slim),
            ("d/public/index.php", ""),
            ("e/composer.json", project),
            ("f/composer.json", project),
            ("f/index.php", ""),
        ]),
        [
            "a Symfony bundle",
            "b CakePHP plugin",
            "c command-line program",
            "d Slim app",
            "e PHP program",
            "f PHP website",
        ]
    );
}

#[test]
fn a_website_with_no_manifest_is_the_highest_folder_with_an_index() {
    assert_eq!(
        apps(&[
            ("go.mod", ""),
            ("site/admin/index.php", ""),
            ("site/index.php", ""),
            ("other/web/index.php", ""),
            ("tests/index.php", ""),
            ("vendor/x/index.php", ""),
            ("lib/composer.json", "{ broken"),
            ("lib/index.php", ""),
        ]),
        ["other PHP website", "site PHP website"]
    );
}

#[test]
fn a_sample_manifest_gives_no_app() {
    assert_eq!(
        apps(&[
            ("stubs/composer.json", LARAVEL),
            ("tests/app/composer.json", LARAVEL),
        ]),
        Vec::<String>::new()
    );
}

#[test]
fn the_served_folder_of_each_framework() {
    let public =
        r#"{"require": {"symfony/framework-bundle": "^8"}, "extra": {"public-dir": "html"}}"#;
    let files = [
        ("a/composer.json", public),
        ("a/bin/console", ""),
        ("a/html/x.css", ""),
        ("b/composer.json", CAKE),
        ("b/webroot/index.php", ""),
        ("c/web/index.php", ""),
    ];
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let found = find(&repo, &PhpFiles::in_memory(&files)).expect("the Apps");
    let webs: Vec<Option<&str>> = found.list.iter().map(|app| app.web.as_deref()).collect();
    assert_eq!(webs, [Some("a/html"), Some("b/webroot"), Some("c/web")]);
    assert_eq!(found.list[2].source, Source::Plain);
    assert_eq!(found.unreadable, Vec::<String>::new());
}
