use ikarita_model::LeftOutReason as Reason;

use super::{Plan, plan};
use crate::apps::find;
use crate::child::PhpFiles;

const APP: &str = r#"{"name": "a/b", "type": "project", "require": {"laravel/framework": "13"}, "bin": ["bin/tool", "bin/shell"],
  "autoload": {"psr-4": {"App\\": "app/", "Database\\Factories\\": "database/factories/"}, "files": ["tests/helpers.php"]}}"#;

/// The plan of each file of a Laravel app beside a plain website.
fn plans(paths: &[&str]) -> Vec<(String, Option<Plan>)> {
    let mut files = vec![
        ("shop/composer.json", APP),
        ("shop/artisan", ""),
        ("shop/bin/tool", "#!/usr/bin/env php\n<?php\n"),
        ("shop/bin/shell", "#!/bin/sh\n"),
        ("site/index.php", ""),
    ];
    files.extend(paths.iter().map(|path| (*path, "")));
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let memory = PhpFiles::in_memory(&files);
    let apps = find(&repo, &memory).expect("the Apps");
    let (plans, _) = plan(&repo, &apps, &memory).expect("a plan");
    paths
        .iter()
        .map(|path| {
            let plan = plans.get(*path).map(|code| code.plan);
            ((*path).to_owned(), plan)
        })
        .collect()
}

#[test]
fn composer_says_which_files_are_kept() {
    let expected = [
        ("shop/app/Models/Order.php", Some(Plan::Kept)),
        ("shop/app/Config/mail.php", Some(Plan::Kept)),
        ("shop/app/Factories/OrderFactory.php", Some(Plan::Kept)),
        ("shop/app/Models/LabTest.php", Some(Plan::Kept)),
        ("shop/app/Models/Test/Question.php", Some(Plan::Kept)),
        ("shop/app/Tests/A.php", Some(Plan::Left(Reason::Tests))),
        ("shop/tests/helpers.php", Some(Plan::Left(Reason::Tests))),
        ("shop/examples/a.php", Some(Plan::Left(Reason::Examples))),
        (
            "shop/database/factories/A.php",
            Some(Plan::Left(Reason::Scripts)),
        ),
        ("shop/scripts/a.php", Some(Plan::Left(Reason::Scripts))),
        (
            "shop/config/app.php",
            Some(Plan::Left(Reason::Configuration)),
        ),
        (
            "shop/routes/web.php",
            Some(Plan::Left(Reason::Configuration)),
        ),
        (
            "shop/public/index.php",
            Some(Plan::Left(Reason::Configuration)),
        ),
        ("shop/rector.php", Some(Plan::Left(Reason::Configuration))),
        ("shop/_ide_helper.php", Some(Plan::Left(Reason::Generated))),
        (
            "shop/storage/framework/a.php",
            Some(Plan::Left(Reason::Built)),
        ),
        ("shop/other/a.php", Some(Plan::Outside)),
        ("shop/resources/views/a.php", None),
        ("shop/resources/views/a.blade.php", None),
        ("site/lib/db.php", Some(Plan::Kept)),
        ("site/config/db.php", Some(Plan::Kept)),
        ("site/templates/page.php", Some(Plan::Kept)),
        ("site/tests/a.php", Some(Plan::Left(Reason::Tests))),
        (
            "site/wp-includes/version.php",
            Some(Plan::Left(Reason::ThirdParty)),
        ),
        ("site/wp-login.php", Some(Plan::Left(Reason::ThirdParty))),
    ];
    let paths: Vec<&str> = expected.iter().map(|(path, _)| *path).collect();
    let expected: Vec<(String, Option<Plan>)> = expected
        .iter()
        .map(|(path, plan)| ((*path).to_owned(), *plan))
        .collect();
    assert_eq!(plans(&paths), expected);
}

#[test]
fn a_program_of_bin_is_kept_when_it_is_php() {
    let found = plans(&["shop/app/A.php"]);
    assert_eq!(found[0].1, Some(Plan::Kept));
    let files = [
        ("composer.json", APP),
        ("artisan", ""),
        ("bin/tool", "#!/usr/bin/env php\n"),
        ("bin/shell", "#!/bin/sh\n"),
    ];
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let memory = PhpFiles::in_memory(&files);
    let apps = find(&repo, &memory).expect("the Apps");
    let (plans, loose) = plan(&repo, &apps, &memory).expect("a plan");
    assert_eq!(plans.keys().collect::<Vec<_>>(), ["bin/tool"]);
    assert!(loose.is_empty());
}
