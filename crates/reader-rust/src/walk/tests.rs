use super::*;

/// One occurrence with its module path written out, for the tests.
#[derive(Debug)]
struct Shown {
    path: Vec<String>,
    code: Place,
    span: Option<Span>,
    file: Option<String>,
    folder: Option<String>,
    description: Option<Text>,
}

fn walk(texts: &[(&str, &str)], root: &str) -> (Vec<Shown>, Vec<String>, Vec<NotLookedFor>) {
    let files: BTreeSet<String> = texts.iter().map(|(path, _)| (*path).to_owned()).collect();
    let mut sources = Sources::from_texts(texts);
    let mut walker = Walker::new(&files, &mut sources);
    let found = walker.target(root);
    let tests = walker.test_files.iter().cloned().collect();
    let shown = found
        .into_iter()
        .map(|occurrence| Shown {
            path: walker
                .ids
                .segments(occurrence.module)
                .into_iter()
                .map(str::to_owned)
                .collect(),
            code: occurrence.code,
            span: occurrence.span,
            file: occurrence.file,
            folder: occurrence.folder,
            description: occurrence.description,
        })
        .collect();
    (shown, tests, walker.not_looked_for)
}

fn paths(found: &[Shown]) -> Vec<String> {
    found
        .iter()
        .map(|occurrence| occurrence.path.join("::"))
        .collect()
}

#[test]
fn files_and_inline_modules_give_occurrences_in_source_order() {
    let (found, _, entries) = walk(
        &[
            (
                "src/lib.rs",
                "mod routes;\n/// Admin.\nmod admin {\n    mod users;\n}\nmod missing;\n",
            ),
            ("src/routes.rs", "//! Routes.\nmod orders;\n"),
            ("src/routes/orders.rs", ""),
            ("src/admin/users.rs", ""),
        ],
        "src/lib.rs",
    );
    assert_eq!(
        paths(&found),
        ["routes", "routes::orders", "admin", "admin::users"]
    );
    assert_eq!(found[0].folder.as_deref(), Some("src/routes"));
    assert_eq!(
        found[0].description.as_ref().map(|text| text.text.as_str()),
        Some("Routes.")
    );
    assert_eq!(found[2].code, Place::line("src/lib.rs", 3));
    assert_eq!(
        found[2].span,
        Some(Span {
            path: "src/lib.rs".to_owned(),
            first_line: 2,
            last_line: 5
        })
    );
    assert_eq!(
        found[2].description.as_ref().map(|text| text.place.clone()),
        Some(Place::line("src/lib.rs", 2))
    );
    assert_eq!(
        entries,
        vec![NotLookedFor {
            text: NO_FILE.to_owned(),
            place: Some(Place::line("src/lib.rs", 6)),
        }]
    );
}

#[test]
fn the_outer_doc_of_a_file_module_is_in_the_holder_file() {
    let (found, _, _) = walk(
        &[
            ("src/lib.rs", "\n/// Orders.\nmod orders;\n"),
            ("src/orders.rs", "fn f() {}\n"),
        ],
        "src/lib.rs",
    );
    let place = found[0].description.as_ref().map(|text| text.place.clone());
    assert_eq!(place, Some(Place::line("src/lib.rs", 2)));
}

#[test]
fn test_modules_give_test_files_and_no_occurrence() {
    let (found, tests, entries) = walk(
        &[
            (
                "src/lib.rs",
                "mod tests;\n#[cfg(test)]\nmod unit;\n#[cfg(all(test, unix))]\nmod inline { mod deep; }\n#[cfg(not(test))]\nmod real {}\n#[cfg(test)]\nmod gone;\n",
            ),
            ("src/tests.rs", ""),
            ("src/unit.rs", "mod fixtures;\n"),
            ("src/unit/fixtures.rs", ""),
            ("src/inline/deep.rs", ""),
        ],
        "src/lib.rs",
    );
    assert_eq!(paths(&found), ["tests", "real"]);
    assert_eq!(
        tests,
        ["src/inline/deep.rs", "src/unit.rs", "src/unit/fixtures.rs"]
    );
    assert!(entries.is_empty());
}

#[test]
fn a_loop_by_path_is_not_followed() {
    let (found, _, _) = walk(
        &[
            ("src/lib.rs", "mod cycle;\n"),
            ("src/cycle.rs", "#[path = \"cycle.rs\"]\nmod back;\n"),
        ],
        "src/lib.rs",
    );
    assert_eq!(paths(&found), ["cycle", "cycle::back"]);
    assert_eq!(found[1].file.as_deref(), Some("src/cycle.rs"));
    assert_eq!(found[1].folder, None);
}

#[test]
fn a_file_with_a_syntax_error_keeps_its_modules_and_has_no_description() {
    let (found, _, _) = walk(
        &[
            ("src/lib.rs", "/// Parser.\nmod parser;\n"),
            (
                "src/parser.rs",
                "//! Doc.\nmod tokens;\nfn f() { let = ; }\n",
            ),
            ("src/parser/tokens.rs", "//! Tokens.\n"),
        ],
        "src/lib.rs",
    );
    assert_eq!(paths(&found), ["parser", "parser::tokens"]);
    assert_eq!(found[0].description, None);
    assert!(found[1].description.is_some());
}

#[test]
fn a_second_item_that_reaches_a_walked_file_is_a_part_but_the_file_is_not_walked_again() {
    let (found, _, entries) = walk(
        &[
            ("src/lib.rs", "mod a;\n#[path = \"a.rs\"]\nmod b;\n"),
            ("src/a.rs", "mod inner;\n"),
            ("src/a/inner.rs", ""),
        ],
        "src/lib.rs",
    );
    assert_eq!(paths(&found), ["a", "a::inner", "b"]);
    assert_eq!(
        entries,
        vec![NotLookedFor {
            text: SECOND_ITEM.to_owned(),
            place: Some(Place::line("src/lib.rs", 3)),
        }]
    );
}

#[test]
fn a_doubling_chain_of_path_files_is_walked_in_linear_time() {
    let texts: Vec<(String, String)> = (0..30)
        .map(|at| {
            let next = at + 1;
            let text = if next < 30 {
                format!("#[path = \"f{next}.rs\"]\nmod a;\n#[path = \"f{next}.rs\"]\nmod b;\n")
            } else {
                String::new()
            };
            (format!("src/f{at}.rs"), text)
        })
        .collect();
    let texts: Vec<(&str, &str)> = texts
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let start = std::time::Instant::now();
    let (found, _, entries) = walk(&texts, "src/f0.rs");
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
    assert_eq!(found.len(), 2 * 29);
    assert_eq!(entries.len(), 29);
}

#[test]
fn a_chain_of_a_thousand_path_files_does_not_recurse() {
    let texts: Vec<(String, String)> = (0..1_000)
        .map(|at| {
            let text = format!("#[path = \"f{}.rs\"]\nmod a;\n", at + 1);
            (format!("src/f{at}.rs"), text)
        })
        .collect();
    // A small stack: the walk must not need one frame for each file.
    let found = std::thread::Builder::new()
        .stack_size(256 << 10)
        .spawn(move || {
            let texts: Vec<(&str, &str)> = texts
                .iter()
                .map(|(path, text)| (path.as_str(), text.as_str()))
                .collect();
            walk(&texts, "src/f0.rs").0.len()
        })
        .ok()
        .and_then(|handle| handle.join().ok());
    assert_eq!(found, Some(999));
}

#[test]
fn an_absolute_path_gives_no_file_and_the_entry() {
    let (found, _, entries) = walk(
        &[
            ("src/lib.rs", "#[path = \"/src/a.rs\"]\nmod a;\n"),
            ("src/a.rs", ""),
        ],
        "src/lib.rs",
    );
    assert!(found.is_empty());
    assert_eq!(
        entries,
        vec![NotLookedFor {
            text: NO_FILE.to_owned(),
            place: Some(Place::line("src/lib.rs", 2)),
        }]
    );
}

#[test]
fn a_test_file_with_a_syntax_error_gives_no_entry() {
    let files: BTreeSet<String> = ["src/lib.rs", "src/tests.rs", "src/broken.rs"]
        .iter()
        .map(|path| (*path).to_owned())
        .collect();
    let mut sources = Sources::from_texts(&[
        ("src/lib.rs", "#[cfg(test)]\nmod tests;\nmod broken;\n"),
        ("src/tests.rs", "fn f( {\n"),
        ("src/broken.rs", "fn f() { let = ; }\n"),
    ]);
    let mut walker = Walker::new(&files, &mut sources);
    walker.target("src/lib.rs");
    let errors: Vec<&str> = walker.syntax_errors.iter().map(String::as_str).collect();
    assert_eq!(errors, ["src/broken.rs"]);
}

/// Walks one root file on the large stack: the number of occurrences, and
/// true when the file counts as a file with a syntax error.
fn walk_on_large_stack(text: String) -> (usize, bool) {
    ikarita_model::on_large_stack("test", crate::stack::STACK, move || {
        let files = BTreeSet::from(["src/lib.rs".to_owned()]);
        let mut sources = Sources::from_texts(&[("src/lib.rs", text.as_str())]);
        let mut walker = Walker::new(&files, &mut sources);
        let found = walker.target("src/lib.rs").len();
        (found, !walker.syntax_errors.is_empty())
    })
    .expect("the thread starts")
}

#[test]
fn deep_files_under_the_limits_finish_on_the_large_stack() {
    let bangs = format!(
        "fn f(){{ let x = {}a; }}\nmod after {{}}\n",
        "!".repeat(1_000)
    );
    let nested = format!("{}{}", "mod a {\n".repeat(3_000), "}\n".repeat(3_000));
    let generics = format!(
        "type T = {}u8{};\nmod after {{}}\n",
        "Vec<".repeat(3_900),
        ">".repeat(3_900)
    );
    for (text, count) in [(bangs, 1), (nested, 3_000), (generics, 1)] {
        assert_eq!(walk_on_large_stack(text), (count, false));
    }
}

#[test]
fn each_hostile_form_is_a_file_with_a_syntax_error_and_never_aborts() {
    // Each size is above the measured overflow of its form (see the guard).
    let n = 120_000;
    let forms = [
        format!("fn f() {}{}", "{".repeat(n), "}".repeat(n)),
        format!("fn f() {{ let x = {}a{}; }}", "(".repeat(n), ")".repeat(n)),
        format!("fn f() {{ let x = {}a{}; }}", "[".repeat(n), "]".repeat(n)),
        format!("{}{}", "mod a {".repeat(n), "}".repeat(n)),
        format!("type T = {}u8{};", "Vec<".repeat(n), ">".repeat(n)),
        format!("type T = {}u8;", "&".repeat(n)),
        format!("fn f() {{ let x = {}a; }}", "!".repeat(n * 3)),
        format!("fn f() {{ let x = {}a; }}", "- ".repeat(n * 3)),
        format!("fn f() {{ {}a; }}", "return ".repeat(n)),
        format!("fn f() {{ let x = {}a; }}", "|x| ".repeat(n)),
        format!("fn f() {{ {}a; }}", "a = ".repeat(n * 2)),
        format!("#[doc = {}1{}]\nmod a;\n", "(".repeat(n), ")".repeat(n)),
    ];
    for form in forms {
        let start: String = form.chars().take(30).collect();
        let (_, error) = walk_on_large_stack(form);
        assert!(error, "{start}");
    }
}
