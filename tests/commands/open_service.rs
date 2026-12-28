//! `open --service` and the variable of the service (10c, 12g; D192): the
//! page of the mode `local` allows requests only to its share service and
//! names it in one `<meta>`; the address is checked as `share` checks it,
//! before the repository, and is never in the snapshot (14a, rule 6). The
//! page of `open --out` has no share service.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use super::harness::{Ran, TestRepo};
use super::messages::assert_error;

/// Runs the tool with `CI=true` (no browser opens) and the variables.
fn run(repo: &TestRepo, args: &[&str], variable: Option<&str>) -> Ran {
    let ci = OsString::from("true");
    let value = OsString::from(variable.unwrap_or(""));
    let mut env = vec![("CI", &ci)];
    if variable.is_some() {
        env.push(("IKARITA_SHARE_SERVICE", &value));
    }
    repo.run_with(args, &env)
}

/// The page that `open` wrote in the cache folder.
fn written(ran: &Ran) -> String {
    let path = ran
        .stdout
        .lines()
        .chain(ran.stderr.lines())
        .find(|line| line.trim().ends_with(".html"))
        .unwrap_or_else(|| panic!("no page: {}{}", ran.stdout, ran.stderr));
    fs::read_to_string(PathBuf::from(path.trim())).expect("the page")
}

/// The policy of a page and the address of its `<meta>` of the service.
fn service_of(page: &str) -> (String, Option<String>) {
    const META: &str = "<meta http-equiv=\"Content-Security-Policy\" content=\"";
    let start = page.find(META).expect("the policy") + META.len();
    let policy = page[start..start + page[start..].find('"').expect("its end")].to_owned();
    const SERVICE: &str = "<meta name=\"ikarita-share-service\" content=\"";
    let service = page.find(SERVICE).map(|at| {
        let start = at + SERVICE.len();
        page[start..start + page[start..].find('"').expect("its end")].to_owned()
    });
    (policy, service)
}

fn assert_service(page: &str, address: &str) {
    let (policy, service) = service_of(page);
    assert!(
        policy.starts_with(&format!(
            "default-src 'none'; connect-src {address}; script-src "
        )),
        "{policy}"
    );
    assert_eq!(service.as_deref(), Some(address));
    // Never in the snapshot.
    let data = &page[page.find("id=\"ikarita-data\"").expect("the data block")..];
    let data = &data[..data.find("</script>").expect("its end")];
    let host = address.split("://").nth(1).expect("a host");
    assert!(!data.contains(host), "the snapshot names {host}");
}

#[test]
fn the_local_page_allows_only_its_share_service() {
    let repo = TestRepo::with_example("example-shop");
    // The default.
    let ran = run(&repo, &["open"], None);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_service(&written(&ran), "https://ikarita.dev");
    // The variable, in its normalised form.
    let ran = run(&repo, &["open"], Some("https://Share.Example.COM:443/"));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_service(&written(&ran), "https://share.example.com");
    // The option comes before the variable.
    let ran = run(
        &repo,
        &["open", "--service", "http://localhost:8787"],
        Some("https://share.example.com"),
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_service(&written(&ran), "http://localhost:8787");
    // The JSON result does not change. Its page has a path with a process id
    // and a hash, so the two results are compared: a search for the port in
    // the text can find it there by chance.
    let plain = json_of(&run(&repo, &["open", "--json"], None));
    let ran = run(
        &repo,
        &["open", "--service", "http://127.0.0.1:8787", "--json"],
        None,
    );
    assert_eq!(json_of(&ran), plain, "{}", ran.stdout);
}

/// The JSON of `open`, without the size of the page, which holds the address.
fn json_of(ran: &Ran) -> Value {
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let mut value: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let bytes = value["open"]
        .as_object_mut()
        .and_then(|open| open.remove("bytes"));
    assert!(bytes.is_some_and(|size| size.is_u64()), "{ran:?}");
    value
}

#[test]
fn a_bad_address_stops_open_before_the_repository() {
    // Not a repository: the address is checked first.
    let repo = TestRepo::new();
    for address in [
        "http://example.com",
        "https://example.com/path",
        "https://user@example.com",
        "https://example.com;script-src",
    ] {
        let text = run(&repo, &["open", "--service", address], None);
        let json = run(&repo, &["open", "--service", address, "--json"], None);
        assert_error(
            &text,
            &json,
            "bad-service",
            &format!(
                "the address of the share service is not valid: {address}. Use https://<host>, or http://localhost:<port> for a local test."
            ),
        );
    }
    let ran = run(&repo, &["open"], Some("ftp://example.com"));
    assert_eq!(ran.code, Some(2));
    assert!(
        ran.stderr.starts_with(
            "ikarita: the address of the share service is not valid: ftp://example.com."
        ),
        "{}",
        ran.stderr
    );
}

#[test]
fn the_page_of_out_has_no_share_service() {
    let repo = TestRepo::with_example("example-shop");
    // The variable does not apply to `--out`, also when it is not valid.
    let ran = run(
        &repo,
        &["open", "--out", "map.html"],
        Some("ftp://example.com"),
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.root.join("map.html")).expect("the page");
    let (policy, service) = service_of(&page);
    assert!(!policy.contains("connect-src"), "{policy}");
    assert_eq!(service, None);
    // The option cannot go with `--out`.
    let text = run(
        &repo,
        &[
            "open",
            "--out",
            "map.html",
            "--service",
            "https://a.example",
        ],
        None,
    );
    let json = run(
        &repo,
        &[
            "open",
            "--out",
            "map.html",
            "--service",
            "https://a.example",
            "--json",
        ],
        None,
    );
    assert_error(
        &text,
        &json,
        "usage",
        "--service cannot go with --out. Run \"ikarita open --help\".",
    );
}
