use crate::parse::PhpParser;

/// Each address as `<line> <host>`, with `*` for one of a request.
fn hosts(code: &str) -> (Vec<String>, Option<u32>) {
    let file = PhpParser::new()
        .expect("parser")
        .code(&format!("<?php\n{code}\n"));
    let mut list: Vec<(u32, String)> = file
        .addresses
        .iter()
        .map(|a| {
            let sign = if a.request { "*" } else { "" };
            (a.line, format!("{} {}{sign}", a.line, a.host))
        })
        .collect();
    list.sort();
    (
        list.into_iter().map(|(_, text)| text).collect(),
        file.host_dynamic,
    )
}

#[test]
fn the_requests_of_php_and_their_clients() {
    let (found, open) = hosts(
        "Http::get('https://a.dev/x');
$client->request('GET', 'https://b.dev/x');
$c = curl_init('https://c.dev');
curl_setopt($c, CURLOPT_URL, 'https://d.dev/x');
curl_setopt($c, CURLOPT_REFERER, 'https://no.dev');
curl_setopt_array($c, [CURLOPT_POST => true, CURLOPT_URL => \"https://e.dev/{$x}\"]);
new Client(['base_uri' => 'https://f.dev/v1/']);
file_get_contents('https://g.dev/' . $id);
new \\GuzzleHttp\\Psr7\\Request('POST', 'https://h.dev');
echo 'https://link.dev'; $q = env('P', 'https://sqs.us-east-1.amazonaws.com/your-account-id');
Http::baseUrl(env('X_URL', 'https://i.dev'))->post('/x');
$y->post(sprintf('https://j.dev/%s', $id));
",
    );
    assert_eq!(
        found,
        [
            "2 a.dev*",
            "3 b.dev*",
            "4 c.dev*",
            "5 d.dev*",
            "6 no.dev",
            "7 e.dev*",
            "8 f.dev*",
            "9 g.dev*",
            "10 h.dev*",
            "11 link.dev",
            "12 i.dev*",
            "13 j.dev*"
        ]
    );
    assert_eq!(open, None);
}

#[test]
fn a_name_gives_its_address() {
    let (found, open) = hosts(
        "class C {
    const BASE = 'https://a.dev/v1';
    private string $url = 'https://b.dev';
    function __construct(private $other = 'https://c.dev') {}
    function a() { Http::get(self::BASE . '/x'); Http::get(\"{$this->url}/y\"); }
    function b() { $u = 'https://d.dev'; $v = $u . '/z'; $this->client->get($v); Http::get($this->other); }
    function c() { Http::get('https://' . $host . '/x'); Http::get($base ?? 'https://e.dev'); }
    function d() { $w = 'https://f.dev'; $w = 'https://g.dev'; Http::get($w); }
}",
    );
    assert_eq!(
        found,
        [
            "3 a.dev*", "4 b.dev*", "5 c.dev*", "7 d.dev*", "8 e.dev*", "9 f.dev", "9 g.dev"
        ]
    );
    assert_eq!(open, Some(8));
}

#[test]
fn a_local_address_has_its_port_and_its_variable() {
    let file = PhpParser::new().expect("parser").code(
        "<?php\n$a = env('AGENT_URL', 'http://127.0.0.1:4100/x');\n$b = 'http://localhost:9200';\n$c = 'http://localhost/x';\n",
    );
    let found: Vec<(u16, Option<&str>, u32)> = file
        .locals
        .iter()
        .map(|l| (l.port, l.variable.as_deref(), l.line))
        .collect();
    assert_eq!(found, [(4100, Some("AGENT_URL"), 2), (9200, None, 3)]);
    assert!(file.addresses.is_empty());
}

#[test]
fn an_address_in_a_comment_only_gives_no_second_walk() {
    let has = |source: &str| {
        let start = source.find("/*").expect("a comment");
        let end = source.find("*/").expect("its end") + 2;
        super::has_address(source, std::slice::from_ref(&(start..end)))
    };
    assert!(!has("<?php /* https://a.dev */ $a = 1;"));
    assert!(has("<?php /* https://a.dev */ $a = 'https://b.dev';"));
    assert!(has("<?php $a = 'https://b.dev'; /* x */"));
}
