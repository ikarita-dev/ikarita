use crate::parse::{JsFile, JsParser};

fn read(path: &str, source: &str) -> JsFile {
    JsParser::new().expect("grammars").read(path, source)
}

/// The addresses as `(host, request, line)`, sorted.
fn hosts(file: &JsFile) -> Vec<(String, bool, u32)> {
    let mut list: Vec<_> = file
        .addresses
        .iter()
        .filter(|a| a.variable.is_none())
        .map(|a| (a.host.clone(), a.request, a.line))
        .collect();
    list.sort();
    list
}

fn one(host: &str, request: bool, line: u32) -> (String, bool, u32) {
    (host.to_owned(), request, line)
}

#[test]
fn the_files_of_the_example_addresses_js() {
    let source = r#"import { Resend } from "resend";
const API = "https://api.resend.com";
export async function send() { await fetch(`${API}/emails`); }
const url = `https://api.nasa.gov/planetary/apod?date=${day}`; await fetch(url);
fetch("https://images-api.nasa.gov/search?q=" + q);
fetch(`https://api.github.com/repos/${r}`);
export const BOOKING = "https://cal.acme-booking.dev/meet";
document.createElementNS("http://www.w3.org/2000/svg", "svg");
fetch("http://localhost:8025/api"); fetch("http://10.0.0.5/x"); fetch("http://mailpit:8025");
// https://api.typeform.com in a comment
const note = "see https://api.typeform.com";
fetch(`https://${region}.api.acme.dev/x`);
const client = axios.create({ baseURL: "https://api.typeform.com" });
"#;
    let file = read("src/all.ts", source);
    assert_eq!(
        hosts(&file),
        [
            one("api.github.com", true, 6),
            one("api.nasa.gov", true, 4),
            one("api.resend.com", true, 2),
            one("api.typeform.com", true, 13),
            one("cal.acme-booking.dev", false, 7),
            one("images-api.nasa.gov", true, 5),
            one("www.w3.org", false, 8),
        ]
    );
    assert_eq!(file.host_dynamic, Some(12));
}

#[test]
fn jsx_imports_and_types_do_not_count() {
    let source = r#"import x from "https://esm.sh/x";
export { y } from "https://esm.sh/y";
const z = require("https://cdn.acme.dev/z.js");
const w = import("https://cdn.acme.dev/w.js");
type T = "https://types.acme.dev";
export function Footer() {
  return <footer><a href="https://status.acme.dev">https://text.acme.dev</a>
    <Script src="https://challenges.cloudflare.com/x.js" />
    <img src={"https://img.acme.dev/a.png"} />
    <button onClick={() => fetch("https://api.acme.dev/click")}>Go</button>
  </footer>;
}
"#;
    let file = read("src/Footer.tsx", source);
    assert_eq!(hosts(&file), [one("api.acme.dev", true, 10)]);
}

#[test]
fn each_request_name() {
    let names = [
        "fetch",
        "$fetch",
        "ofetch",
        "axios",
        "ky",
        "got",
        "request",
        "get",
        "post",
        "put",
        "patch",
        "api.delete",
        "head",
        "fetchJson",
        "api.get",
        "this.http.post",
        "ky.patch",
    ];
    for name in names {
        let file = read("a.ts", &format!("{name}(\"https://api.acme.dev/x\");\n"));
        assert_eq!(hosts(&file), [one("api.acme.dev", true, 1)], "{name}");
    }
    for name in ["new Request", "new WebSocket", "new EventSource"] {
        let file = read("a.ts", &format!("{name}(\"wss://api.acme.dev/x\");\n"));
        assert_eq!(hosts(&file), [one("api.acme.dev", true, 1)], "{name}");
    }
    for name in ["send", "fetcher", "mailLink", "new URL", "log", "fetchy"] {
        let file = read("a.ts", &format!("{name}(\"https://api.acme.dev/x\");\n"));
        assert_eq!(hosts(&file), [one("api.acme.dev", false, 1)], "{name}");
    }
}

#[test]
fn each_row_of_the_table_of_the_head() {
    let cases = [
        "fetch(`https://api.acme.dev/${x}`)",
        "fetch(\"https://api.acme.dev\" + path)",
        "fetch(custom ?? \"https://api.acme.dev\")",
        "fetch(custom || \"https://api.acme.dev\")",
        "fetch(withQuery(\"https://api.acme.dev/v1\", pairs))",
        "fetch(new URL(\"https://api.acme.dev/v1\"))",
        "fetch(String(\"https://api.acme.dev/v1\"))",
        "fetch(\"https://api.acme.dev\".trim())",
        "fetch((\"https://api.acme.dev\"))",
        "fetch(await (\"https://api.acme.dev\"))",
        "fetch(\"https://api.acme.dev\" as string)",
        "fetch(\"https://api.acme.dev\"!)",
    ];
    for case in cases {
        let file = read("a.ts", &format!("{case};\n"));
        assert_eq!(hosts(&file), [one("api.acme.dev", true, 1)], "{case}");
    }
}

#[test]
fn a_chain_of_four_names_and_of_five() {
    let four =
        "const d = \"https://api.acme.dev\"; const c = d; const b = c; const a = b;\nfetch(a);\n";
    assert_eq!(hosts(&read("a.ts", four)), [one("api.acme.dev", true, 1)]);
    let five = "const e = \"https://api.acme.dev\"; const d = e; const c = d; const b = c; const a = b;\nfetch(a);\n";
    assert_eq!(hosts(&read("a.ts", five)), [one("api.acme.dev", false, 1)]);
}

#[test]
fn a_binding_in_its_function_then_at_the_top() {
    let source = r#"const BASE = "https://top.acme.dev";
function one() { const BASE = "https://one.acme.dev"; return fetch(BASE); }
function two() { const BASE = "https://two.acme.dev"; return BASE; }
function three() { return fetch(BASE); }
"#;
    assert_eq!(
        hosts(&read("a.ts", source)),
        [
            one("one.acme.dev", true, 2),
            one("top.acme.dev", true, 1),
            one("two.acme.dev", false, 3),
        ]
    );
}

#[test]
fn a_loop_and_a_name_of_another_file_give_no_head() {
    let source =
        "import { BASE } from \"./config\";\nlet a = b; let b = a;\nfetch(a); fetch(BASE);\n";
    let file = read("a.ts", source);
    assert!(file.addresses.is_empty());
}

#[test]
fn the_paths_of_the_own_site() {
    let source = r#"fetch(`/api/forecast${q}`);
fetch("/api/items?limit=5");
send("PATCH", "/api/v1/items");
fetch("//cdn.acme.dev/x.js");
fetch(`/api/v1/items/${id}`);
fetch(`/api/places?type=${t}`);
const PATH = "/api/orders"; fetch(PATH, { method: "POST" });
fetch(path);
"#;
    let file = read("src/a.ts", source);
    let paths: Vec<(&str, bool, u32)> = file
        .path_calls
        .iter()
        .map(|p| (p.path.as_str(), p.open, p.line))
        .collect();
    assert_eq!(
        paths,
        [
            ("/api/forecast", true, 1),
            ("/api/items", false, 2),
            ("/api/v1/items/", true, 5),
            ("/api/places", false, 6),
            ("/api/orders", false, 7),
        ]
    );
}

#[test]
fn the_method_of_a_path_call() {
    let source = r#"fetch("/a");
fetch("/b", { method: "post", headers: {} });
fetch("/c", { method: verb });
fetch("/d", { ...options });
axios.delete("/e");
fetch("/f", options);
fetch("/g", { body: "x" });
"#;
    let file = read("src/a.ts", source);
    let methods: Vec<(&str, Option<&str>)> = file
        .path_calls
        .iter()
        .map(|p| (p.path.as_str(), p.method.as_deref()))
        .collect();
    assert_eq!(
        methods,
        [
            ("/a", Some("GET")),
            ("/b", Some("POST")),
            ("/c", None),
            ("/d", None),
            ("/e", Some("DELETE")),
            ("/f", None),
            ("/g", Some("GET")),
        ]
    );
}

#[test]
fn a_request_call_reads_a_variable() {
    let source = "export default { fetch(req, env) { return fetch(env.WEBHOOK_URL, { method: \"POST\" }); } };\nfetch(process.env.API_URL + \"/x\");\n";
    let file = read("src/index.ts", source);
    let variables: Vec<(&str, u32)> = file
        .addresses
        .iter()
        .filter_map(|a| a.variable.as_deref().map(|v| (v, a.line)))
        .collect();
    assert_eq!(variables, [("WEBHOOK_URL", 1), ("API_URL", 2)]);
}
