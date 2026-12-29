use ikarita_model::CodeParser;

use super::*;
use crate::parse::PyParser;

fn of(code: &str) -> Outline {
    PyParser::new().expect("a parser").code(code).outline
}

fn function<'o>(outline: &'o Outline, name: &str) -> &'o Function {
    let mut all = outline.functions.iter();
    all.find(|own| own.name == name).expect("the function")
}

fn name(own: &str) -> Ex {
    Ex::Name(own.to_owned())
}

fn text(own: &str, line: u32) -> Ex {
    Ex::Text(own.to_owned(), line)
}

/// The value of the first name of the function.
fn value(code: &str) -> Ex {
    let outline = of(&format!("x = {code}\n"));
    match outline.functions[0].binds.last() {
        Some((_, Bind::Value(Some(ex), _))) => ex.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_function_in_a_function_and_a_method_have_the_names_around_them() {
    let outline = of(
        "def create_app(board):\n    app = FastAPI()\n    @app.get('/a')\n    async def health(db=Depends(get_db)) -> str:\n        return 'ok'\n    return app\n\nclass Board(Base):\n    db: Database\n    def __init__(self, path):\n        self.db = Database(path)\n    @property\n    def size(self): return 1\n",
    );
    let names: Vec<&str> = outline
        .functions
        .iter()
        .map(|own| own.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "",
            "create_app",
            "create_app.health",
            "Board.__init__",
            "Board.size"
        ]
    );
    let health = function(&outline, "create_app.health");
    assert_eq!((health.line, health.end, health.around), (4, 5, 1));
    assert_eq!(health.decorators.len(), 1);
    assert_eq!(health.parameters[0].name, "db");
    assert_eq!(health.gives, [text("ok", 5)]);
    let create = function(&outline, "create_app");
    assert_eq!((create.line, create.end), (1, 6));
    assert_eq!(create.gives, [name("app")]);
    let board = &outline.classes[0];
    assert_eq!((board.name.as_str(), board.line), ("Board", 8));
    assert_eq!(board.bases, [name("Base")]);
    let fields: Vec<&str> = board.fields.iter().map(|own| own.0.as_str()).collect();
    assert_eq!(fields, ["db", "__init__", "size"]);
    assert_eq!((board.sets[0].0.as_str(), board.sets[0].1), ("db", 3));
}

#[test]
fn a_text_keeps_its_parts_and_a_hole_for_each_other_one() {
    assert_eq!(value("'a' \"b\" '''c'''"), text("abc", 1));
    assert_eq!(value("('a'\n  'b')"), text("ab", 1));
    assert_eq!(value(r#""a\n\"b\"""#), text("a\n\"b\"", 1));
    assert_eq!(value(r"r'\d'"), text(r"\d", 1));
    assert_eq!(
        value("f'FROM {table} {{x}}'"),
        Ex::Sum(vec![text("FROM ", 1), name("table"), text(" {x}", 1)], 1)
    );
    assert_eq!(
        value("SELECT + ' WHERE id = ?'"),
        Ex::Sum(vec![name("SELECT"), text(" WHERE id = ?", 1)], 1)
    );
    assert_eq!(
        value("'FROM p' + (' WHERE a' if on else '')"),
        Ex::Sum(
            vec![
                text("FROM p", 1),
                Ex::Either(vec![text(" WHERE a", 1), text("", 1)])
            ],
            1
        )
    );
    assert_eq!(
        value("'SELECT %s FROM %s a 1%%' % (1, table)"),
        Ex::Sum(
            vec![
                text("SELECT ", 1),
                Ex::Hole,
                text(" FROM ", 1),
                name("table"),
                text(" a 1%", 1)
            ],
            1
        )
    );
}

#[test]
fn a_docstring_is_no_text_of_the_code() {
    let outline = of("def f():\n    \"\"\"Select a row from the list.\"\"\"\n    g('SELECT 1')\n");
    let f = function(&outline, "f");
    assert_eq!(f.runs.len(), 1);
}

#[test]
fn a_type_with_its_arguments_and_a_type_in_a_text() {
    let outline =
        of("def f(a: Annotated[Db, Depends(get_db)], b: 'Board', c: Db | None = None): pass\n");
    let alias = value("Annotated[Db, Depends(get_db)]");
    let f = function(&outline, "f");
    assert_eq!(f.parameters[0].of.as_ref(), Some(&alias));
    assert_eq!(f.parameters[1].of, Some(text("Board", 1)));
    assert_eq!(
        f.parameters[2].of,
        Some(Ex::Either(vec![name("Db"), Ex::Hole]))
    );
}

#[test]
fn the_names_of_a_with_a_for_and_a_lambda() {
    let outline = of(
        "def f(db):\n    with db.open() as c, lock:\n        for t in ('a', 'b'):\n            c.execute(f'DELETE FROM {t}')\n    for n, k in (('x', 1), ('y', 2)):\n        pass\n    db.read(lambda c: c.get(1))\n    if (m := db.next()):\n        yield m\n",
    );
    let f = function(&outline, "f");
    let kinds: Vec<(&str, bool)> = f
        .binds
        .iter()
        .map(|(name, bind)| (name.as_str(), matches!(bind, Bind::Each(_))))
        .collect();
    assert_eq!(
        kinds,
        [
            ("c", false),
            ("", false),
            ("t", true),
            ("n", false),
            ("k", false),
            ("m", false)
        ]
    );
    // The item of a row: no code writes such an expression.
    assert!(matches!(&f.binds[3].1, Bind::Value(Some(Ex::Index(_, at)), None) if at.len() == 1));
    assert!(matches!(&f.binds[4].1, Bind::Value(Some(Ex::Index(_, at)), None) if at.len() == 2));
    assert_eq!(f.gives, [name("m")]);
    let Ex::Call(read) = &f.runs[4] else {
        panic!("{:?}", f.runs);
    };
    assert_eq!(read.line, 7);
    assert!(matches!(&read.args[0], Ex::Many(body) if body.len() == 1));
}

#[test]
fn a_class_of_a_table_of_an_orm_says_it() {
    let outline = of(
        "class A(SQLModel, table=True): pass\nclass B(Base):\n    __tablename__ = 'b'\nclass C(Base): pass\n",
    );
    let tables: Vec<bool> = outline.classes.iter().map(|own| own.is_table).collect();
    assert_eq!(tables, [true, true, false]);
}

#[test]
fn a_file_of_a_very_deep_expression_and_a_broken_file_stop() {
    let deep = format!("x = {}1{}\n", "[".repeat(300), "]".repeat(300));
    assert!(!of(&deep).functions.is_empty());
    let _ = of("def f(:\n  x = \n");
}
