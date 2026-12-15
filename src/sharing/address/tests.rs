use std::ffi::OsString;

use super::{Address, Target, default_service, given_service, service_variable};

fn normal(text: &str) -> Option<String> {
    Address::parse(text).map(|address| address.text())
}

#[test]
fn the_valid_addresses_and_their_normalised_form() {
    // 14a, "Tests", 6.
    assert_eq!(
        normal("https://IKARITA.dev:443/").as_deref(),
        Some("https://ikarita.dev")
    );
    assert_eq!(
        normal("http://localhost:80").as_deref(),
        Some("http://localhost")
    );
    for (given, wanted) in [
        ("https://example.com", "https://example.com"),
        ("https://example.com/", "https://example.com"),
        (
            "https://Share.Example.COM:8443",
            "https://share.example.com:8443",
        ),
        ("http://127.0.0.1:8787", "http://127.0.0.1:8787"),
        ("http://[::1]:8787/", "http://[::1]:8787"),
        ("https://10.0.0.5", "https://10.0.0.5"),
        ("https://[2001:DB8::1]:443", "https://[2001:db8::1]"),
    ] {
        assert_eq!(normal(given).as_deref(), Some(wanted), "{given}");
    }
}

#[test]
fn the_refused_addresses() {
    for bad in [
        "http://example.com",
        "https://example.com/path",
        "https://example.com//",
        "https://user@example.com",
        "https://user:pass@example.com",
        "https://example.com?x=1",
        "https://example.com#k",
        "https://",
        "https://:443",
        "https://example.com:",
        "https://example.com:0",
        "https://example.com:65536",
        "https://example.com:+80",
        "https://exa mple.com",
        "https://-example.com",
        "https://example..com",
        "https://[not-v6]",
        "ftp://example.com",
        "example.com",
        "",
        "http://localhost.example.com",
    ] {
        assert_eq!(normal(bad), None, "{bad}");
    }
}

#[test]
fn the_default_the_option_and_the_variable() {
    let variable = service_variable();
    assert_eq!(
        default_service(),
        format!("https://{}.dev", ikarita_model::NAME)
    );
    assert_eq!(given_service(None, &[]), default_service());
    let set = vec![(
        OsString::from(&variable),
        OsString::from("https://a.example"),
    )];
    assert_eq!(given_service(None, &set), "https://a.example");
    // The option wins over the variable.
    assert_eq!(
        given_service(Some("https://b.example"), &set),
        "https://b.example"
    );
    // An empty variable counts as not set.
    let empty = vec![(OsString::from(&variable), OsString::new())];
    assert_eq!(given_service(None, &empty), default_service());
}

#[test]
fn the_argument_of_unshare() {
    let id = "3q2-7wAAAAC-ASNFZ4mrzQ";
    assert_eq!(Target::parse(id), Some(Target::Id(id.to_owned())));
    let link = format!("https://IKARITA.dev:443/s/{id}#k=AAEC&view=impact");
    let Some(Target::Link { service, id: found }) = Target::parse(&link) else {
        panic!("a link");
    };
    assert_eq!(service.text(), "https://ikarita.dev");
    assert_eq!(found, id);
    assert!(matches!(
        Target::parse(&format!("http://127.0.0.1:8787/s/{id}")),
        Some(Target::Link { .. })
    ));
    for bad in [
        "3q2-7wAAAAC-ASNFZ4mrz",
        "3q2+7wAAAAC-ASNFZ4mrzQ",
        &format!("https://ikarita.dev/x/{id}"),
        &format!("https://ikarita.dev/s/{id}/"),
        &format!("https://ikarita.dev/s/{id}?a=b"),
        &format!("http://example.com/s/{id}"),
        &format!("https://user@ikarita.dev/s/{id}"),
        "https://ikarita.dev",
        "",
    ] {
        assert_eq!(Target::parse(bad), None, "{bad}");
    }
}
