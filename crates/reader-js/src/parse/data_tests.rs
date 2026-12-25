//! The tests of what a file says about its tables and its side.

use super::tests::read;
use crate::data_calls::Side;

#[test]
fn the_tables_and_the_queries_of_a_file() {
    let file = read(
        "db/bikes.ts",
        "export const bikes = pgTable(\"bikes\", {});\ndb.select().from(bikes);\ndb.insert(bikes).values({});\nprisma.repair.findMany();\ntx.repair.update({});\n",
    );
    assert_eq!(file.tables.len(), 1);
    assert_eq!(file.tables[0].table, "bikes");
    let queries: Vec<(&str, bool, u32)> = file
        .queries
        .iter()
        .map(|own| (own.name.as_str(), own.writes, own.line))
        .collect();
    let all = [
        ("bikes", false, 2),
        ("bikes", true, 3),
        ("repair", false, 4),
        ("repair", true, 5),
    ];
    assert_eq!(queries, all);
}

#[test]
fn only_a_directive_before_the_code_proves_the_side() {
    let side = |text: &str| read("a.ts", text).side;
    assert_eq!(
        side("// A form.\n\"use client\";\nf();\n"),
        Some(Side::Browser)
    );
    assert_eq!(side("'use server';\n"), Some(Side::Actions));
    assert_eq!(side("f();\n\"use client\";\n"), None);
}

#[test]
fn the_matcher_of_the_code_before_the_routes() {
    let matcher = |value: &str| {
        let text = format!("export const config = {{ matcher: {value} }};\n");
        read("proxy.ts", &text).matcher.map(|own| own.patterns)
    };
    let list = |all: &[&str]| Some(all.iter().map(|own| (*own).to_owned()).collect());
    assert_eq!(matcher("\"/a\""), list(&["/a"]));
    assert_eq!(
        matcher("[\"/a/:path*\", \"/b\"]"),
        list(&["/a/:path*", "/b"])
    );
    assert_eq!(matcher("[{ source: \"/a\" }]"), list(&["/a"]));
    // A pattern that is no fixed text proves nothing.
    assert_eq!(matcher("[path]"), list(&[]));
    assert_eq!(
        read("proxy.ts", "export const config = {};\n").matcher,
        None
    );
}

#[test]
fn the_names_of_the_imports_and_the_elements_that_get_them() {
    let file = read(
        "app/page.tsx",
        "import { start, type Own } from \"./actions\";\nimport Form from \"./form\";\nconst a = <Form action={start} />;\nconst b = <form action={start.bind(null, 1)} />;\nconst c = <p title={other} />;\n",
    );
    let taken: Vec<(&str, &str)> = file
        .taken
        .iter()
        .map(|own| (own.name.as_str(), own.module.as_str()))
        .collect();
    assert_eq!(taken, [("start", "./actions"), ("default", "./form")]);
    let given: Vec<(&str, &str, u32)> = file
        .given
        .iter()
        .map(|own| (own.element.as_str(), own.local.as_str(), own.line))
        .collect();
    assert_eq!(given, [("Form", "start", 3), ("form", "start", 4)]);
}

#[test]
fn the_whole_path_of_each_call_and_the_functions_that_pass_one_on() {
    let calls = |text: &str| -> Vec<(String, String)> {
        let file = read("hooks/a.ts", text);
        let all = file.route_calls.into_iter();
        all.map(|own| (own.name, own.path)).collect()
    };
    let one = |name: &str, path: &str| (name.to_owned(), path.to_owned());
    let hook = "const url = `/api/teams/${slug}/keys?a=${b}`;\nuseSWR(() => { return slug ? url : null; }, fetcher);\n";
    assert_eq!(calls(hook), [one("useSWR", "/api/teams/…/keys")]);
    let query = "useQuery({ queryFn: () => get(team ? `/teams/${team}/links` : \"/links\") });\n";
    assert_eq!(
        calls(query),
        [one("get", "/teams/…/links"), one("get", "/links")]
    );
    let edit = "useUpdateQuery(`/goals${id ? `/${id}` : \"\"}`);\n";
    assert_eq!(
        calls(edit),
        [
            one("useUpdateQuery", "/goals/…"),
            one("useUpdateQuery", "/goals")
        ]
    );
    let passes = |text: &str| -> Vec<(String, String, bool)> {
        let all = read("lib/a.ts", text).passes.into_iter();
        all.map(|own| (own.name, own.before, own.whole)).collect()
    };
    assert_eq!(
        passes("const ask = async (path: string) => fetch(`/api${path}`);\n"),
        [("ask".to_owned(), "/api".to_owned(), true)]
    );
    assert_eq!(
        passes(
            "export function useSave(path) { return useMutation({ mutationFn: (data) => post(path, data) }); }\n"
        ),
        [("useSave".to_owned(), String::new(), false)]
    );
    assert_eq!(
        passes("function f(id) { return fetch(`/api/${id}/x`); }\n"),
        []
    );
}
