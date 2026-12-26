//! The machine values, their order and the tree of roles (02a, 02b, 03a).

use super::{
    FactKind, FactName, Form, Interface, LeftOutReason, Output, ReaderId, Role, StoreKind,
};

fn texts<T: Copy>(all: &[T], text: fn(T) -> &'static str) -> Vec<&'static str> {
    all.iter().map(|value| text(*value)).collect()
}

#[test]
fn each_list_has_the_machine_values_of_the_spec_in_its_order() {
    assert_eq!(
        texts(Role::ALL, Role::as_str),
        ["app", "inside", "data", "outside", "job"]
    );
    assert_eq!(texts(Form::ALL, Form::as_str), ["plain", "cut"]);
    assert_eq!(
        texts(StoreKind::ALL, StoreKind::as_str),
        ["d1", "r2", "kv", "queue", "durable-object"]
    );
    assert_eq!(
        texts(Output::ALL, Output::as_str),
        ["library", "binary", "worker", "desktop-app", "website"]
    );
    assert_eq!(
        texts(Interface::ALL, Interface::as_str),
        ["rest", "mcp", "utcp", "cli", "worker", "desktop"]
    );
    assert_eq!(
        texts(FactKind::ALL, FactKind::as_str),
        [
            "cargo-dependency",
            "go-import",
            "package-dependency",
            "import",
            "binding",
            "served-folder",
            "served-folder-above",
            "use-line",
            "path",
            "package",
            "consumes",
            "runs",
            "address",
            "calls",
            "calls-route",
            "calls-action",
            "constant",
            "class-name",
            "reads-folder",
            "runs-route",
            "shows-page",
            "includes-template",
            "loads-script",
            "uses-setting",
            "sends-mail"
        ]
    );
    assert_eq!(
        texts(FactName::ALL, FactName::as_str),
        [
            "binding",
            "database-name",
            "bucket-name",
            "queue-name",
            "class-name",
            "defined-in",
            "script-name",
            "schedule",
            "local-schedule",
            "queue",
            "route",
            "class",
            "command",
            "environment",
            "producer",
            "consumer",
            "worker",
            "wrangler-file",
            "vercel-file",
            "schedule-file",
            "host",
            "package",
            "schema",
            "default-of",
            "variable",
            "variable-by-name",
            "base-class",
            "module",
            "files",
            "folders",
            "shown-at",
            "served-at",
            "urls",
            "runs-in"
        ]
    );
    assert_eq!(
        texts(ReaderId::ALL, ReaderId::as_str),
        ["rust", "go", "wrangler", "js", "ruby", "php", "python"]
    );
    assert_eq!(
        texts(LeftOutReason::ALL, LeftOutReason::as_str),
        [
            "tests",
            "benchmarks",
            "examples",
            "stories",
            "scripts",
            "helpers",
            "configuration",
            "generated",
            "built",
            "types",
            "minified",
            "packaging",
            "third-party"
        ]
    );
}

#[test]
fn the_derived_order_is_the_order_of_the_spec() {
    assert!(Role::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(Output::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(Interface::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(FactKind::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(FactName::ALL.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn each_text_is_read_back_and_an_unknown_text_is_refused() {
    for role in Role::ALL {
        assert_eq!(Role::from_text(role.as_str()), Some(*role));
        let json = serde_json::to_string(role).expect("written");
        assert_eq!(json, format!("\"{role}\""));
        assert_eq!(serde_json::from_str::<Role>(&json).expect("read"), *role);
    }
    assert_eq!(Role::from_text("App"), None);
    assert!(serde_json::from_str::<Role>("\"library\"").is_err());
}

#[test]
fn the_tree_of_parts() {
    let containers: Vec<(Role, Role)> = Role::ALL
        .iter()
        .flat_map(|parent| Role::ALL.iter().map(move |child| (*parent, *child)))
        .filter(|(parent, child)| parent.can_contain(*child))
        .collect();
    assert_eq!(
        containers,
        [(Role::App, Role::Inside), (Role::Inside, Role::Inside)]
    );
    let select = |keep: fn(Role) -> bool| -> Vec<Role> {
        Role::ALL.iter().copied().filter(|r| keep(*r)).collect()
    };
    assert_eq!(
        select(Role::is_level_one),
        [Role::App, Role::Data, Role::Outside, Role::Job]
    );
    assert_eq!(select(Role::is_code), [Role::App, Role::Inside]);
}

#[test]
fn only_a_dependency_in_a_manifest_runs_the_code_of_the_used_app() {
    let dependencies: Vec<FactKind> = FactKind::ALL
        .iter()
        .copied()
        .filter(|fact| fact.is_dependency())
        .collect();
    assert_eq!(
        dependencies,
        [FactKind::CargoDependency, FactKind::PackageDependency]
    );
}

#[test]
fn a_manifest_an_import_and_a_binding_are_exact() {
    let exact: Vec<FactKind> = FactKind::ALL
        .iter()
        .copied()
        .filter(|fact| fact.is_exact())
        .collect();
    assert_eq!(
        exact,
        [
            FactKind::CargoDependency,
            FactKind::GoImport,
            FactKind::PackageDependency,
            FactKind::Import,
            FactKind::Binding,
            FactKind::ServedFolder,
            FactKind::Package,
            FactKind::Consumes,
            FactKind::Runs,
            FactKind::CallsRoute,
            FactKind::CallsAction,
            FactKind::ClassName,
            FactKind::RunsRoute,
            FactKind::ShowsPage,
            FactKind::IncludesTemplate,
            FactKind::LoadsScript,
            FactKind::SendsMail
        ]
    );
}

#[test]
fn the_facts_with_a_name() {
    let named: Vec<FactKind> = FactKind::ALL
        .iter()
        .copied()
        .filter(|fact| fact.has_name())
        .collect();
    assert_eq!(
        named,
        [
            FactKind::Binding,
            FactKind::ServedFolder,
            FactKind::ServedFolderAbove,
            FactKind::Package,
            FactKind::Consumes,
            FactKind::Runs,
            FactKind::Address,
            FactKind::Calls,
            FactKind::CallsRoute,
            FactKind::CallsAction,
            FactKind::Constant,
            FactKind::ClassName,
            FactKind::ReadsFolder,
            FactKind::RunsRoute,
            FactKind::ShowsPage,
            FactKind::IncludesTemplate,
            FactKind::LoadsScript,
            FactKind::UsesSetting,
            FactKind::SendsMail
        ]
    );
}

#[test]
fn only_the_facts_of_a_folder_of_files_only_read() {
    let facts: Vec<FactKind> = FactKind::ALL
        .iter()
        .copied()
        .filter(|fact| fact.only_reads())
        .collect();
    assert_eq!(
        facts,
        [
            FactKind::ServedFolder,
            FactKind::ServedFolderAbove,
            FactKind::ReadsFolder
        ]
    );
}
