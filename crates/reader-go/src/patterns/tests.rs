use ikarita_model::Budget;

use super::{GoSource, GoUnit, PATTERNS, Searches, apply, lines, search_all, unit_of};
use crate::parse::GoParser;

/// A mux from a function of the other file, a chi router and a cobra
/// command: each pattern finds something only with both files.
const ROUTES: &str = "package app\n\nimport (\n\t\"net/http\"\n\n\t\"github.com/go-chi/chi/v5\"\n)\n\nvar mux = newMux()\n\nfunc init() {\n\tmux.HandleFunc(\"GET /orders\", nil)\n\tr := newRouter()\n\tr.Get(\"/items\", nil)\n\troot.AddCommand(serve)\n}\n";

const MAKERS: &str = "package app\n\nimport (\n\t\"net/http\"\n\n\t\"github.com/go-chi/chi/v5\"\n\t\"github.com/spf13/cobra\"\n)\n\nfunc newMux() *http.ServeMux { return http.NewServeMux() }\n\nfunc newRouter() chi.Router { return chi.NewRouter() }\n\nvar root = &cobra.Command{Use: \"app\"}\n\nvar serve = &cobra.Command{Use: \"serve\", Run: run}\n";

const FILES: [(&str, &str); 2] = [("routes.go", ROUTES), ("makers.go", MAKERS)];

/// What each pattern finds alone, as lines.
fn alone() -> Vec<Vec<String>> {
    PATTERNS
        .iter()
        .map(|pattern| lines(&pattern.find(&unit_of(&FILES), &mut Budget::default())))
        .collect()
}

#[test]
fn each_file_is_parsed_one_time_for_each_sweep_whatever_the_patterns() {
    // The sweeps go over the files and give each tree to each pattern
    // (05a, "The memory of the reader"): with two sweeps, a file that the
    // reader did not keep is parsed again two times, not two times for
    // each pattern.
    let mut unit = unit_of(&FILES);
    let found = search_all(&mut unit, &PATTERNS);
    assert_eq!(unit.parses(), 2 * FILES.len());
    let found: Vec<Vec<String>> = found.iter().map(|(found, _)| lines(found)).collect();
    assert_eq!(found, alone());
    assert_eq!(
        found,
        [
            vec!["GET /orders routes.go:12".to_owned()],
            vec!["GET /items routes.go:14".to_owned()],
            vec!["app serve makers.go:16".to_owned()],
        ]
    );
}

#[test]
fn a_kept_tree_is_not_parsed_again() {
    let mut parser = GoParser::new().expect("the grammar loads");
    let files = FILES
        .iter()
        .map(|(path, text)| {
            let (file, syntax) = parser
                .parse_with_tree(text.as_bytes())
                .expect("the test file parses");
            let imports = file.imports.into_iter().filter_map(|i| i.path).collect();
            GoSource::kept((*path).to_owned(), imports, syntax)
        })
        .collect();
    let mut unit = GoUnit::new(files);
    let found = search_all(&mut unit, &PATTERNS);
    assert_eq!(unit.parses(), 0);
    let found: Vec<Vec<String>> = found.iter().map(|(found, _)| lines(found)).collect();
    assert_eq!(found, alone());
    // The last sweep dropped each kept tree after its visit.
    assert!(unit.files.iter().all(|file| !file.is_kept()));
}

#[test]
fn the_first_sweep_runs_while_the_reader_reads_the_files() {
    // The reader gives each tree to the first sweep while it holds it, so
    // a file that it did not keep is parsed again one time only, for the
    // second sweep.
    let mut parser = GoParser::new().expect("the grammar loads");
    let mut searches = Searches::default();
    let mut files = Vec::new();
    for (at, (path, text)) in FILES.iter().enumerate() {
        let (file, syntax) = parser
            .parse_with_tree(text.as_bytes())
            .expect("the test file parses");
        searches.first(at, path, &syntax);
        let imports = file.imports.into_iter().filter_map(|i| i.path).collect();
        files.push(GoSource::text(
            (*path).to_owned(),
            imports,
            (*text).to_owned(),
        ));
    }
    let mut unit = GoUnit::new(files);
    let (entry_points, entries) = apply(&mut unit, searches);
    assert_eq!(unit.parses(), FILES.len());
    assert!(entries.is_empty());
    let mut labels: Vec<String> = entry_points
        .iter()
        .map(|entry| format!("{} {}", entry.pattern, entry.label))
        .collect();
    labels.sort();
    assert_eq!(
        labels,
        [
            "chi-route GET /items",
            "cobra-command app serve",
            "net-http-route GET /orders"
        ]
    );
}
