use super::*;

fn walk(texts: &[(&str, &str)], root: &str) -> (Vec<Occurrence>, Vec<String>, Vec<NotLookedFor>) {
    let files: BTreeSet<String> = texts.iter().map(|(path, _)| (*path).to_owned()).collect();
    let mut sources = Sources::from_texts(texts);
    let mut walker = Walker::new(&files, &mut sources);
    let found = walker.target(root);
    let tests = walker.test_files.iter().cloned().collect();
    (found, tests, walker.not_looked_for)
}

fn paths(found: &[Occurrence]) -> Vec<String> {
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
