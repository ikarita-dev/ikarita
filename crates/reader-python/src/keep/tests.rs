use super::*;

fn of(files: &[&str], path: &str) -> Option<LeftOutReason> {
    let mut files: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
    files.push(path.to_owned());
    files.sort();
    by_path(&Repo::new(&files), ".", path)
}

#[test]
fn each_reason_of_a_path() {
    for (path, reason) in [
        (".venv/lib/a.py", LeftOutReason::ThirdParty),
        ("shop/_vendor/a.py", LeftOutReason::ThirdParty),
        ("shop/tests/a.py", LeftOutReason::Tests),
        ("test-crates/a/b.py", LeftOutReason::Tests),
        ("shop/test_a.py", LeftOutReason::Tests),
        ("shop/a_test.py", LeftOutReason::Tests),
        ("shop/tests.py", LeftOutReason::Tests),
        ("shop/test.py", LeftOutReason::Tests),
        ("examples/a.py", LeftOutReason::Examples),
        ("docs/conf.py", LeftOutReason::Examples),
        ("{{cookiecutter.name}}/a.py", LeftOutReason::Examples),
        ("shop/migrations/0001_initial.py", LeftOutReason::Scripts),
        ("tools/a.py", LeftOutReason::Scripts),
        ("benchmarks/a.py", LeftOutReason::Benchmarks),
        ("noxfile.py", LeftOutReason::Configuration),
        ("shop/a_pb2.py", LeftOutReason::Generated),
        ("build/lib/a.py", LeftOutReason::Built),
    ] {
        assert_eq!(of(&[], path), Some(reason), "{path}");
    }
    for path in [
        "shop/utils/a.py",
        "shop/tasks.py",
        "shop/tools/search.py",
        "shop/python/a.py",
        "shop/contest.py",
        "shop/templates/tags.py",
        "env/a.py",
        "shop/versions/a.py",
    ] {
        assert_eq!(of(&[], path), None, "{path}");
    }
}

#[test]
fn a_virtual_environment_and_the_revisions_of_alembic() {
    assert_eq!(
        of(&["my/pyvenv.cfg"], "my/x/a.py"),
        Some(LeftOutReason::ThirdParty)
    );
    assert_eq!(
        of(&["env/lib/x.py"], "env/a.py"),
        Some(LeftOutReason::ThirdParty)
    );
    let alembic = ["db/env.py", "db/versions/1.py"];
    assert_eq!(
        of(&alembic, "db/versions/2.py"),
        Some(LeftOutReason::Scripts)
    );
    assert_eq!(of(&alembic, "db/env.py"), Some(LeftOutReason::Scripts));
}
