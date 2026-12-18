use super::{ScopeAddresses, format_start, scope_addresses};

fn read(text: &str) -> ScopeAddresses {
    let file = syn::parse_file(text).expect("the test text parses");
    scope_addresses(&file.items)
}

/// The addresses as `(host, request, line)`, sorted.
fn hosts(found: &ScopeAddresses) -> Vec<(String, bool, u32)> {
    let mut list: Vec<_> = found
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
fn the_files_of_the_example_addresses_rust() {
    let text = r#"
async fn ai() { reqwest::Client::new().post("https://api.openai.com/v1/chat/completions").send().await; }
const BASE: &str = "https://api.nasa.gov";
async fn space(client: &Client, day: &str) { client.get(format!("{BASE}/planetary/apod?date={day}")).send().await; }
fn zip(zip: &str) { let url = format!("https://api.zippopotam.us/us/{zip}"); fetch_json(&url); }
fn age(pairs: &[(&str, &str)]) {
    let endpoint = with_query("https://api.agify.io/v1", &pairs);
    Http::get(endpoint);
    let key = std::env::var("AGIFY_API_KEY");
}
fn mail(kind: Kind, key: &str) {
    let (url, key) = match kind { Kind::Mail => ("https://api.zeptomail.com/v1.1/email", key) };
}
async fn edge() {
    Fetch::Url(Url::parse("https://api.telegram.org/bot")?);
    Request::builder().uri("https://hooks.slack.com/services");
}
fn card() -> Value { json!({ "url": "https://www.acme-org.dev" }) }
#[cfg(test)]
mod tests { fn t() { get("https://test.acme.dev"); } }
#[test]
fn a_test() { get("https://test2.acme.dev"); }
#[doc = "https://doc.acme.dev"]
/// https://comment.acme.dev
#[serde(rename = "https://attr.acme.dev")]
struct S;
"#;
    assert_eq!(
        hosts(&read(text)),
        [
            one("api.agify.io", true, 7),
            one("api.nasa.gov", true, 3),
            one("api.openai.com", true, 2),
            one("api.telegram.org", true, 15),
            one("api.zeptomail.com", false, 12),
            one("api.zippopotam.us", true, 5),
            one("hooks.slack.com", true, 16),
        ]
    );
}

#[test]
fn a_host_that_is_not_a_fixed_text_gives_the_line() {
    let found =
        read("fn f(host: &str) {\n    let _ = 1;\n    get(format!(\"https://{}/x\", host));\n}\n");
    assert!(found.addresses.is_empty());
    assert_eq!(found.host_dynamic, Some(3));
}

#[test]
fn each_request_name_and_others() {
    for name in [
        "get",
        "post",
        "put",
        "patch",
        "delete",
        "head",
        "request",
        "fetch",
        "fetch_json",
        "uri",
        "base_url",
    ] {
        let found = read(&format!(
            "fn f(c: C) {{ c.{name}(\"https://api.acme.dev/x\"); }}\n"
        ));
        assert_eq!(hosts(&found), [one("api.acme.dev", true, 1)], "{name}");
        let found = read(&format!(
            "fn f() {{ m::{name}(\"https://api.acme.dev/x\"); }}\n"
        ));
        assert_eq!(hosts(&found), [one("api.acme.dev", true, 1)], "{name}");
    }
    let found = read("fn f() { mail_link(\"https://api.acme.dev/x\"); }\n");
    assert_eq!(hosts(&found), [one("api.acme.dev", false, 1)]);
}

#[test]
fn each_row_of_the_table_of_the_head() {
    for case in [
        "\"https://api.acme.dev\".to_string()",
        "String::from(\"https://api.acme.dev\")",
        "format!(\"https://api.acme.dev/{}\", x)",
        "format!(\"{}/x\", \"https://api.acme.dev\")",
        "format!(\"{b}/x\", b = \"https://api.acme.dev\")",
        "custom.unwrap_or(\"https://api.acme.dev\")",
        "(\"https://api.acme.dev\")",
        "&\"https://api.acme.dev\"",
        "\"https://api.acme.dev\".to_owned() + path",
        "Url::parse(\"https://api.acme.dev\")?",
    ] {
        let found = read(&format!("fn f() {{ get({case}); }}\n"));
        assert_eq!(hosts(&found), [one("api.acme.dev", true, 1)], "{case}");
    }
}

#[test]
fn a_chain_of_four_names_and_of_five_and_a_loop() {
    let four =
        "fn f() { let d = \"https://api.acme.dev\"; let c = d; let b = c; let a = b; get(a); }\n";
    assert_eq!(hosts(&read(four)), [one("api.acme.dev", true, 1)]);
    let five = "fn f() { let e = \"https://api.acme.dev\"; let d = e; let c = d; let b = c; let a = b; get(a); }\n";
    assert_eq!(hosts(&read(five)), [one("api.acme.dev", false, 1)]);
    let looped = "fn f() { let a = b; let b = a; get(a); }\n";
    assert!(read(looped).addresses.is_empty());
}

#[test]
fn two_bindings_of_one_name_in_two_functions() {
    let text = "static BASE: &str = \"https://top.acme.dev\";\nfn one() { let base = \"https://one.acme.dev\"; get(base); }\nfn two() { let base = \"https://two.acme.dev\"; }\nfn three() { get(BASE); }\n";
    assert_eq!(
        hosts(&read(text)),
        [
            one("one.acme.dev", true, 2),
            one("top.acme.dev", true, 1),
            one("two.acme.dev", false, 3),
        ]
    );
}

#[test]
fn a_request_call_reads_a_variable() {
    let text = "async fn f(env: Env) { Fetch::Url(env.var(\"WEBHOOK_URL\")?.to_string().parse()?); get(std::env::var(\"API_URL\").unwrap()); }\n";
    let found = read(text);
    let mut variables: Vec<&str> = found
        .addresses
        .iter()
        .filter_map(|a| a.variable.as_deref())
        .collect();
    variables.sort_unstable();
    assert_eq!(variables, ["API_URL", "WEBHOOK_URL"]);
}

#[test]
fn the_start_of_a_format_string() {
    assert_eq!(
        format_start("https://a.dev/{x}"),
        ("https://a.dev/".to_owned(), false, Some("x"))
    );
    assert_eq!(
        format_start("{{a}}https://b"),
        ("{a}https://b".to_owned(), true, None)
    );
    assert_eq!(format_start("{}/x"), (String::new(), false, Some("")));
}
