use crate::parse::GoParser;

fn read(source: &str) -> (Vec<(String, bool, u32)>, Option<u32>) {
    let file = GoParser::new().unwrap().parse(source.as_bytes()).unwrap();
    let mut list: Vec<_> = file
        .addresses
        .into_iter()
        .map(|a| (a.host, a.request, a.line))
        .collect();
    list.sort();
    (list, file.host_dynamic)
}

fn one(host: &str, request: bool, line: u32) -> (String, bool, u32) {
    (host.to_owned(), request, line)
}

#[test]
fn the_files_of_the_example_addresses_go() {
    let source = r#"package pay

import (
	"fmt"
	"net/http"
	"strings"
)

const baseURL = "https://api.postmarkapp.com"

type Client struct {
	BaseURL string `json:"https://tag.acme.dev"`
}

func Charge() {
	http.Get("https://api.stripe.com/v1/charges")
	http.NewRequest("POST", baseURL+"/email", strings.NewReader(""))
}

func Weather(host string) *Client {
	http.Get(fmt.Sprintf("https://%s/x", host))
	client := &Client{BaseURL: "https://api.weather.gov"}
	link := "https://www.acme-site.dev/help"
	_ = link
	return client
}
"#;
    let (hosts, dynamic) = read(source);
    assert_eq!(
        hosts,
        [
            one("api.postmarkapp.com", true, 9),
            one("api.stripe.com", true, 16),
            one("api.weather.gov", true, 22),
            one("www.acme-site.dev", false, 23),
        ]
    );
    assert_eq!(dynamic, Some(21));
}

#[test]
fn each_request_name_of_go() {
    for name in [
        "http.Get",
        "http.Post",
        "http.PostForm",
        "http.Head",
        "http.NewRequest",
        "http.NewRequestWithContext",
        "websocket.Dial",
        "d.DialContext",
        "c.Get",
    ] {
        let source =
            format!("package a\n\nfunc f() {{\n\t{name}(ctx, \"https://api.acme.dev/x\")\n}}\n");
        assert_eq!(read(&source).0, [one("api.acme.dev", true, 4)], "{name}");
    }
    let source = "package a\n\nfunc f() {\n\tlog.Print(\"https://api.acme.dev/x\")\n}\n";
    assert_eq!(read(source).0, [one("api.acme.dev", false, 4)]);
}

#[test]
fn the_head_through_sprintf_a_call_and_names() {
    let source = r#"package a

var top = "https://top.acme.dev"

func f(id string) {
	u := fmt.Sprintf("https://one.acme.dev/items/%s", id)
	http.Get(u)
	http.Get(fmt.Sprintf("%s/x", top))
	v, _ := url.Parse("https://two.acme.dev/x")
	http.Get(v.String())
	http.Get(strings.TrimSuffix("https://three.acme.dev/", "/"))
}
"#;
    assert_eq!(
        read(source).0,
        [
            one("one.acme.dev", true, 6),
            one("three.acme.dev", true, 11),
            one("top.acme.dev", true, 3),
            one("two.acme.dev", false, 9),
        ]
    );
}
