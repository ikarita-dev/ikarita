use super::*;
use crate::run;

fn engine_of(files: &[(&str, &str)]) -> (Vec<String>, Option<String>, Option<u32>) {
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(files);
    let run = run::run(&repo, &mut code).expect("a run");
    let kept: Vec<&str> = run.kept.iter().map(String::as_str).collect();
    let engine = engine(&repo, &run, 0, &kept, &code).expect("an engine");
    (
        engine.variants,
        engine.file.map(|place| place.path),
        engine.default.and_then(|place| place.line),
    )
}

fn is(engine: &str, file: &str, line: Option<u32>) -> (Vec<String>, Option<String>, Option<u32>) {
    (vec![engine.to_owned()], Some(file.to_owned()), line)
}

const DRIVER: (&str, &str) = ("requirements.txt", "psycopg2-binary\n");
const NONE: (&str, &str) = ("requirements.txt", "sqlalchemy\n");

#[test]
fn each_step_gives_the_engine() {
    let django = "DATABASES = {'default': {'ENGINE': 'django.db.backends.mysql'}}\n";
    assert_eq!(
        engine_of(&[DRIVER, ("a/settings.py", django)]),
        is("mysql", "a/settings.py", None)
    );
    let address = "e = create_engine('sqlite:///x.db')\n";
    assert_eq!(
        engine_of(&[DRIVER, ("db.py", address)]),
        is("sqlite", "db.py", None)
    );
    let default = "u = os.getenv('DATABASE_URL', 'sqlite:///x.db')\n";
    assert_eq!(
        engine_of(&[DRIVER, ("db.py", default)]),
        is("postgresql", "requirements.txt", None)
    );
    let example = ("  .env.example", "");
    let _ = example;
    let env = (
        ".env.example",
        "SECRET=x\nDATABASE_URL=\"mysql+pymysql://u:secret@h/d\"\n",
    );
    assert_eq!(
        engine_of(&[NONE, env, ("db.py", default)]),
        is("mysql", ".env.example", Some(2))
    );
    assert_eq!(
        engine_of(&[NONE, ("db.py", default)]),
        is("sqlite", "db.py", Some(1))
    );
    assert_eq!(
        engine_of(&[NONE, ("db.py", "x = 1\n")]).0,
        Vec::<String>::new()
    );
}

#[test]
fn a_choice_in_the_same_file_makes_a_default() {
    let settings = "DATABASES = {'default': {'ENGINE': 'django.db.backends.sqlite3'}}\nif os.getenv('DB') == 'postgres':\n    DATABASES = {'default': {'ENGINE': 'django.db.backends.postgresql'}}\n";
    assert_eq!(
        engine_of(&[NONE, ("a/settings.py", settings)]),
        is("sqlite", "a/settings.py", Some(1))
    );
}

#[test]
fn the_reader_never_opens_an_env_file() {
    let env = (".env", "DATABASE_URL=mysql://u:p@h/d\n");
    assert_eq!(
        engine_of(&[NONE, env, ("db.py", "x = 1\n")]).0,
        Vec::<String>::new()
    );
}
