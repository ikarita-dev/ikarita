use ikarita_model::PackageFact;

use crate::apps::PyFiles;
use crate::paths::Repo;
use crate::{facts, run};

fn packages(files: &[(&str, &str)]) -> Vec<PackageFact> {
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(files);
    let run = run::run(&repo, &mut code).expect("a run");
    facts::facts(&repo, &run, &code)
        .expect("the facts")
        .packages
}

/// `from: package (variants) in manifest:line`, `+` for a declared one.
fn short(files: &[(&str, &str)]) -> Vec<String> {
    packages(files)
        .into_iter()
        .map(|fact| {
            let sign = if fact.declared { "+" } else { "" };
            format!(
                "{sign}{} {}({}) {}:{}",
                fact.from
                    .as_str()
                    .split_once(':')
                    .map_or("", |(_, path)| path),
                fact.name,
                fact.variants.join(","),
                fact.manifest,
                fact.place.line.unwrap_or(0)
            )
        })
        .collect()
}

#[test]
fn a_package_that_a_manifest_names_and_code_imports() {
    let list = "stripe==17\npsycopg2-binary\npytest\nboto3\n";
    assert_eq!(
        short(&[
            ("requirements.txt", list),
            (
                "pay.py",
                "import stripe\nfrom google import genai\nimport psycopg2.extras\n"
            ),
            (
                "store.py",
                "import boto3\ns = boto3.client('s3')\nt = boto3.client('sts')\n"
            ),
        ]),
        [
            "+. boto3(s3,sts) requirements.txt:4",
            "+. psycopg2-binary() requirements.txt:2",
            "+. stripe() requirements.txt:1",
            "pay.py google-genai() pay.py:2",
            "pay.py psycopg2-binary() requirements.txt:3",
            "pay.py stripe() requirements.txt:1",
            "store.py boto3(s3) requirements.txt:2",
            "store.py boto3(sts) requirements.txt:3",
        ]
    );
}

#[test]
fn a_module_of_the_repository_is_no_service() {
    let files = [
        ("a.py", "import slack\nimport redis\n"),
        ("slack.py", "x = 1\n"),
    ];
    assert_eq!(short(&files), ["a.py redis() a.py:2"]);
}

#[test]
fn the_database_of_django_and_a_model_of_hugging_face() {
    let settings = "DATABASES = {'default': {'ENGINE': 'django.db.backends.postgresql'}}\n";
    let found = packages(&[
        ("requirements.txt", "django\ntransformers\n"),
        ("shop/settings.py", settings),
        ("shop/models.py", "from django.db import models\n"),
        (
            "shop/ai.py",
            "from transformers import AutoModel\nM = AutoModel.from_pretrained('acme/tiny')\n",
        ),
    ]);
    let short: Vec<(&str, Vec<String>, bool, Option<&str>)> = found
        .iter()
        .map(|f| {
            (
                f.name.as_str(),
                f.variants.clone(),
                f.declared,
                f.schema.as_ref().map(|place| place.path.as_str()),
            )
        })
        .collect();
    assert_eq!(
        short,
        [
            (
                "transformers",
                vec!["from-pretrained".to_owned()],
                false,
                None
            ),
            (
                "django",
                vec!["postgresql".to_owned()],
                false,
                Some("shop/settings.py")
            ),
        ]
    );
}

#[test]
fn no_part_of_an_address_leaves_the_reader() {
    let found = packages(&[
        ("requirements.txt", "sqlalchemy\n"),
        (
            "db.py",
            "from sqlalchemy import create_engine\ne = create_engine(os.getenv('U', 'postgresql://boss:hunter2@db.acme.dev/x'))\nd = os.getenv('DATABASE_URL', 'postgresql://boss:hunter2@db.acme.dev/x')\n",
        ),
    ]);
    let text = format!("{found:?}");
    assert!(text.contains("postgresql"));
    assert!(!text.contains("hunter2") && !text.contains("acme"));
}
