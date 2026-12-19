use crate::parse::{FoundAddress, RbParser};

fn found(source: &str) -> (Vec<(String, bool, u32)>, Option<u32>) {
    let file = RbParser::new().expect("parser").code(source);
    let mut list: Vec<(String, bool, u32)> = file
        .addresses
        .iter()
        .map(
            |FoundAddress {
                 host,
                 request,
                 line,
             }| (host.clone(), *request, *line),
        )
        .collect();
    list.sort();
    (list, file.host_dynamic)
}

fn one(host: &str, request: bool, line: u32) -> (String, bool, u32) {
    (host.to_owned(), request, line)
}

#[test]
fn net_http_with_uri_and_a_constant() {
    let source = r##"class Mailer
  API_URL = "https://api.parcelpost.dev/v1/send".freeze
  STATUS = "https://status.parcelpost.dev"

  def deliver(body)
    uri = URI(API_URL)
    request = Net::HTTP::Post.new(uri)
    Net::HTTP.start(uri.host, uri.port, use_ssl: true) { |http| http.request(request) }
  end

  def ping
    Net::HTTP.get(URI.parse("#{STATUS}/ping"))
  end
end
"##;
    let (list, dynamic) = found(source);
    assert_eq!(
        list,
        [
            one("api.parcelpost.dev", true, 2),
            one("status.parcelpost.dev", true, 3)
        ]
    );
    assert_eq!(dynamic, None);
}

#[test]
fn post_form_with_a_template_and_uri_join() {
    let source = r##"def notify(token, text)
  uri = URI("https://api.chatline.dev/bot#{token}/send")
  Net::HTTP.post_form(uri, { "text" => text })
end

ORIGIN = "https://places.mapsy.dev"

def search(path)
  uri = URI.join(ORIGIN, path)
  Net::HTTP::Get.new(uri)
end
"##;
    let (list, _) = found(source);
    assert_eq!(
        list,
        [
            one("api.chatline.dev", true, 2),
            one("places.mapsy.dev", true, 6)
        ]
    );
}

#[test]
fn httparty_faraday_and_the_default_of_env_fetch() {
    let source = r##"class Weather
  include HTTParty
  base_uri "https://api.skyfacts.dev"
end

CONN = Faraday.new(url: "https://hooks.pondly.dev")

DEFAULT_URL = "https://mail.postbird.dev/v1".freeze

def send_mail
  HTTParty.post(ENV.fetch("MAIL_URL", DEFAULT_URL))
end

def call(client)
  client.calls.create(url: "https://twiml.phonely.dev/hello.xml")
end

def list(url = "https://lists.gardenly.dev/all.txt")
  HTTParty.get(url)
end
"##;
    let (list, _) = found(source);
    assert_eq!(
        list,
        [
            one("api.skyfacts.dev", true, 3),
            one("hooks.pondly.dev", true, 6),
            one("lists.gardenly.dev", true, 18),
            one("mail.postbird.dev", true, 8),
            one("twiml.phonely.dev", false, 15),
        ]
    );
}

#[test]
fn a_link_is_no_request_and_a_cut_host_is_an_entry() {
    let source = r##"def links(region, name)
  link_to "Docs", "https://docs.toolly.dev/start"
  redirect_to "https://www.shopsy.dev#{request.path}"
  "https://#{region}.api.toolly.dev/x"
end
# Not here: https://comment.toolly.dev
NAMESPACE = "http://www.w3.org/2005/Atom"
LOCAL = "http://localhost:3000"
"##;
    let (list, dynamic) = found(source);
    assert_eq!(
        list,
        [
            one("docs.toolly.dev", false, 2),
            one("www.shopsy.dev", false, 3),
            one("www.w3.org", false, 7),
        ]
    );
    assert_eq!(dynamic, Some(4));
}

#[test]
fn a_chain_of_five_names_and_a_loop_give_no_head() {
    let source = r##"def a
  e = "https://deep.chainy.dev"
  d = e
  c = d
  b = c
  a = b
  HTTParty.get(a)
  x = y
  y = x
  HTTParty.get(x)
end

def other
  HTTParty.get(d)
end
"##;
    let (list, _) = found(source);
    assert_eq!(list, [one("deep.chainy.dev", false, 2)]);
}

#[test]
fn a_file_with_no_address_text_is_not_walked_again() {
    let (list, dynamic) = found("def a\n  get \"/orders\"\nend\n");
    assert!(list.is_empty());
    assert_eq!(dynamic, None);
}
