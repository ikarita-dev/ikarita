use super::super::tests::read;

/// The addresses of a file: `host:line`, with `!` for a request.
fn hosts(source: &str) -> Vec<String> {
    let found = read(source).addresses.found;
    found
        .iter()
        .map(|a| format!("{}{}:{}", if a.request { "!" } else { "" }, a.host, a.line))
        .collect()
}

#[test]
fn each_form_of_a_request() {
    for (code, host) in [
        ("requests.get('https://a.dev/x')", "!a.dev:1"),
        ("client.request('GET', 'https://a.dev')", "!a.dev:1"),
        ("requests.post(url=f'https://a.dev/{x}')", "!a.dev:1"),
        ("s.get('https://a.dev/%s' % x)", "!a.dev:1"),
        ("s.get('https://a.dev/{}'.format(x))", "!a.dev:1"),
        ("s.get(urljoin('https://a.dev', x))", "!a.dev:1"),
        ("s.get(('https://a.dev' '/b') + x)", "!a.dev:1"),
        ("OpenAI(base_url='https://a.dev/v1')", "!a.dev:1"),
        ("s.get(httpx.URL('https://a.dev'))", "!a.dev:1"),
        ("websockets.connect('wss://a.dev/ws')", "!a.dev:1"),
        ("s.get(os.getenv('X', 'https://a.dev'))", "!a.dev:1"),
        (
            "s.get(env('X', default='https://a.dev').rstrip('/'))",
            "!a.dev:1",
        ),
        ("s.get(x or 'https://a.dev')", "!a.dev:1"),
        ("s.get('https://a.dev' if x else y)", "!a.dev:1"),
        ("show('https://a.dev')", "a.dev:1"),
        ("connect('postgresql://a.dev/x')", ""),
        ("s.get('https://a.dev/your-key')", ""),
        ("s.get(b'https://a.dev')", ""),
    ] {
        assert_eq!(hosts(code).concat(), host, "{code}");
    }
}

#[test]
fn an_address_goes_through_names() {
    let code = "BASE = 'https://one.dev'\nV1 = f'{BASE}/v1'\nclass C:\n    ROOT = 'https://two.dev'\n    def __init__(self, base='https://three.dev'):\n        self.base = base\n        self.mine = 'https://four.dev'\n    def a(self):\n        get(V1 + '/x')\n        get(self.ROOT)\n        get(f'{self.mine}/x')\n        get('{}/x'.format(C.ROOT))\n        base = 'https://five.dev'\n        base = 'https://six.dev'\n        get(base)\n    def b(self, url='https://seven.dev'):\n        get(url)\n";
    assert_eq!(
        hosts(code),
        [
            "five.dev:13",
            "!four.dev:7",
            "!one.dev:1",
            "!seven.dev:16",
            "six.dev:14",
            "three.dev:5",
            "!two.dev:4",
        ]
    );
}

#[test]
fn a_comment_and_a_docstring_give_no_address() {
    let file = read(
        "\"\"\"See https://a.dev.\"\"\"\n# https://b.dev\nx = 1\ndef f():\n    'https://c.dev'\n",
    );
    assert_eq!(file.addresses, super::Addresses::default());
}

#[test]
fn a_local_address_an_open_host_and_a_name_of_another_file() {
    let found = read(
        "import os, requests\nfrom shop.config import settings\nfrom shop import config\nA = os.environ.get('ACME_URL', 'http://localhost:9000/x')\nB = 'http://127.0.0.1:81'\nrequests.get(f'https://{host}/x')\nrequests.get(f'{settings.api_url}/x')\nrequests.get(config.BASE + '/x')\nrequests.get(name)\ndata.get(key.value)\n",
    )
    .addresses;
    let locals: Vec<_> = found
        .locals
        .iter()
        .map(|l| (l.port, l.address.as_str(), l.variable.as_deref(), l.line))
        .collect();
    assert_eq!(
        locals,
        [
            (9000, "http://localhost:9000/x", Some("ACME_URL"), 4),
            (81, "http://127.0.0.1:81", None, 5),
        ]
    );
    assert_eq!(found.open, Some(6));
    let named: Vec<&str> = found.named.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        named,
        [
            "key.value",
            "shop.config.BASE",
            "shop.config.settings.api_url"
        ]
    );
}

#[test]
fn a_default_before_an_if_and_a_property() {
    let code = "class C:\n    @property\n    def url(self):\n        return 'https://one.dev/x'\n    def a(self):\n        post(self.url)\n        u = 'https://two.dev/x'\n        if self.eu:\n            u = 'https://eu.two.dev/x'\n        u += '/close'\n        post(u)\n        if x:\n            v = 'https://three.dev'\n        else:\n            v = 'https://four.dev'\n        post(v)\n        if y:\n            w = 'https://five.dev'\n        post(w)\n";
    assert_eq!(
        hosts(code),
        [
            "eu.two.dev:9",
            "!five.dev:18",
            "four.dev:15",
            "!one.dev:4",
            "three.dev:13",
            "!two.dev:7",
        ]
    );
}
