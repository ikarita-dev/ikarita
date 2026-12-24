use super::toml::Pyproject;
use super::*;

fn project(text: &str) -> Manifest {
    match pyproject("api/pyproject.toml", text) {
        Pyproject::Project(manifest) => *manifest,
        _ => panic!("no project"),
    }
}

fn names(list: &[Required]) -> Vec<(&str, Option<&str>, u32)> {
    list.iter()
        .map(|r| (r.name.as_str(), r.version.as_deref(), r.line))
        .collect()
}

#[test]
fn the_form_of_a_requirement() {
    let one = |text: &str| required(text, "r", 1).map(|r| (r.name, r.extras, r.version));
    let version = |text: &str| Some(text.to_owned());
    assert_eq!(
        one("PyMySQL[Rsa, ed_25519] >= 1.0,<2 ; python_version > '3'"),
        Some((
            "pymysql".into(),
            vec!["rsa".into(), "ed-25519".into()],
            version(">= 1.0,<2")
        ))
    );
    assert_eq!(one("a.b__c"), Some(("a-b-c".into(), vec![], None)));
    assert_eq!(one("x (>=1)"), Some(("x".into(), vec![], version(">=1"))));
    assert_eq!(
        one("x @ https://example.com/x.whl"),
        Some(("x".into(), vec![], None))
    );
    assert_eq!(one(""), None);
}

#[test]
fn a_project_of_the_standard() {
    let manifest = project(
        "[build-system]\nrequires = [\"hatchling\"]\n[project]\nname = \"shop\"\ndescription = \"Sells tea.\"\ndependencies = [\n  \"django>=5\",\n  \"stripe\",\n]\ndynamic = [\"version\"]\n[project.optional-dependencies]\npg = [\"psycopg\"]\ntest = [\"pytest\"]\n[project.scripts]\nshop = \"shop:main\"\n[dependency-groups]\ndev = [\"ruff\"]\n[tool.hatch.build.targets.wheel]\npackages = [\"src/shop\"]\n",
    );
    assert_eq!(manifest.name.as_deref(), Some("shop"));
    assert_eq!(
        manifest.description,
        Some(("Sells tea.".into(), "api/pyproject.toml".into(), 5))
    );
    assert_eq!(
        names(&manifest.requires),
        [("django", Some(">=5"), 7), ("stripe", None, 8)]
    );
    assert_eq!(names(&manifest.optional), [("psycopg", None, 12)]);
    assert!(manifest.package && !manifest.dynamic);
    assert_eq!(manifest.roots, ["api/src"]);
}

#[test]
fn a_project_of_poetry_and_of_uv() {
    let manifest = project(
        "[tool.poetry]\nname = \"shop\"\npackages = [{ include = \"shop\", from = \"lib\" }]\n[tool.poetry.dependencies]\npython = \"^3.12\"\nfastapi = \"^0.1\"\ncelery = { version = \"5\", extras = [\"redis\"] }\nmoney = { path = \"../money\" }\npsycopg = { version = \"3\", optional = true }\n[tool.poetry.group.dev.dependencies]\npytest = \"*\"\n",
    );
    assert_eq!(
        names(&manifest.requires),
        [("fastapi", Some("^0.1"), 6), ("celery", Some("5"), 7)]
    );
    assert_eq!(manifest.requires[1].extras, ["redis"]);
    assert_eq!(names(&manifest.optional), [("psycopg", Some("3"), 9)]);
    assert_eq!(
        manifest.locals,
        [("money".into(), "api/pyproject.toml".into(), 8)]
    );
    assert_eq!(manifest.roots, ["api/lib"]);
    assert!(!manifest.package);
    let app = project("[build-system]\n[project]\nname = \"a\"\n[tool.uv]\npackage = false\n");
    assert!(!app.package);
}

#[test]
fn a_file_of_tools_is_no_project() {
    assert!(matches!(
        pyproject(
            "pyproject.toml",
            "[tool.ruff]\n[dependency-groups]\n[tool.uv.workspace]\n"
        ),
        Pyproject::Tools
    ));
    assert!(matches!(
        pyproject("pyproject.toml", "{{ x }}"),
        Pyproject::Unreadable
    ));
}

#[test]
fn a_project_that_builds_rust_code() {
    let manifest = project(
        "[build-system]\nrequires = [\"maturin>=1\"]\nbuild-backend = \"maturin\"\n[tool.maturin]\npython-source = \"python\"\nmodule-name = \"quick._core\"\n",
    );
    assert_eq!(
        manifest.maturin,
        Some((Some("api/python".into()), Some("quick._core".into())))
    );
}

#[test]
fn the_older_files() {
    let cfg = setup_cfg(
        "setup.cfg",
        "[metadata]\nname = shop\ndescription = Sells tea.\n[options]\npackage_dir =\n    =src\ninstall_requires =\n    django>=5\n    stripe\n[options.entry_points]\nconsole_scripts =\n    shop = shop:main\n",
    )
    .expect("a project");
    assert_eq!(cfg.name.as_deref(), Some("shop"));
    assert_eq!(
        names(&cfg.requires),
        [("django", Some(">=5"), 8), ("stripe", None, 9)]
    );
    let script = ("shop".to_owned(), "shop:main".to_owned());
    assert_eq!(
        (cfg.roots, cfg.scripts),
        (vec!["src".to_owned()], vec![script])
    );
    assert_eq!(
        setup_cfg("setup.cfg", "[flake8]\nmax-line-length = 100\n"),
        None
    );

    let files = |path: &str| -> Result<Option<String>, ()> {
        Ok(match path {
            "requirements.txt" => Some("-r requirements/prod.txt\n-r requirements/dev.txt\n".into()),
            "requirements/prod.txt" => Some(
                "# c\nDjango==5.1  # web\n--index-url x\npsycopg[binary]>=3 --hash=sha256:1\n-e ../packages/money\n-r ../requirements.txt\n".into(),
            ),
            _ => Some("pytest\n".into()),
        })
    };
    let list = requirements("requirements.txt", files).expect("a list");
    assert_eq!(
        names(&list.requires),
        [("django", Some("==5.1"), 2), ("psycopg", Some(">=3"), 4)]
    );
    assert_eq!(
        list.locals,
        [("packages/money".into(), "requirements/prod.txt".into(), 5)]
    );
    let pip = pipfile(
        "Pipfile",
        "[packages]\nflask = \"*\"\n[dev-packages]\npytest = \"*\"\n",
    )
    .expect("a file");
    assert_eq!(names(&pip.requires), [("flask", None, 2)]);
}
