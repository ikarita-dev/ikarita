use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::LeftOutReason;

use super::{Code, status};

fn code(app: Option<usize>, reason: Option<LeftOutReason>) -> Code {
    Code { app, reason }
}

#[test]
fn the_example_js_one_time_helper() {
    let plan: BTreeMap<String, Code> = [
        (
            "scripts/send.ts",
            code(Some(0), Some(LeftOutReason::Scripts)),
        ),
        ("lib/march-mail.ts", code(Some(0), None)),
        ("lib/sign.ts", code(Some(0), None)),
        ("lib/mail.ts", code(Some(0), None)),
        ("lib/alone.ts", code(Some(0), None)),
        ("app/page.tsx", code(Some(0), None)),
    ]
    .into_iter()
    .map(|(path, code)| (path.to_owned(), code))
    .collect();
    let edges: HashMap<String, Vec<String>> = [
        ("scripts/send.ts", vec!["lib/march-mail.ts", "lib/mail.ts"]),
        ("lib/march-mail.ts", vec!["lib/sign.ts"]),
        ("app/page.tsx", vec!["lib/mail.ts"]),
    ]
    .into_iter()
    .map(|(from, to)| (from.to_owned(), to.into_iter().map(str::to_owned).collect()))
    .collect();
    let found = status(&plan, &HashMap::new(), &edges, &HashSet::new());
    let helpers: Vec<&str> = found
        .left
        .iter()
        .filter(|(_, reason)| **reason == LeftOutReason::Helpers)
        .map(|(path, _)| path.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(helpers, ["lib/march-mail.ts", "lib/sign.ts"]);
    assert!(found.kept.contains("lib/mail.ts") && found.kept.contains("lib/alone.ts"));
}

#[test]
fn an_import_of_kept_code_brings_a_file_back_through_other_such_files() {
    let plan: BTreeMap<String, Code> = [
        ("src/main.ts", code(Some(0), None)),
        (
            "src/routes.gen.ts",
            code(Some(0), Some(LeftOutReason::Generated)),
        ),
        (
            "scripts/plan.ts",
            code(Some(0), Some(LeftOutReason::Scripts)),
        ),
        (
            "src/other.gen.ts",
            code(Some(0), Some(LeftOutReason::Generated)),
        ),
    ]
    .into_iter()
    .map(|(path, code)| (path.to_owned(), code))
    .collect();
    let edges: HashMap<String, Vec<String>> = [
        ("src/main.ts", vec!["src/routes.gen.ts"]),
        ("src/routes.gen.ts", vec!["scripts/plan.ts"]),
    ]
    .into_iter()
    .map(|(from, to)| (from.to_owned(), to.into_iter().map(str::to_owned).collect()))
    .collect();
    let found = status(&plan, &HashMap::new(), &edges, &HashSet::new());
    assert!(found.kept.contains("src/routes.gen.ts") && found.kept.contains("scripts/plan.ts"));
    assert_eq!(
        found.left.get("src/other.gen.ts"),
        Some(&LeftOutReason::Generated)
    );
}
