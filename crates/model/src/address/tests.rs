use super::{Address, address_of, is_reserved};

fn host(text: &str) -> Address {
    Address::Host(text.to_owned())
}

#[test]
fn each_row_of_the_table_what_an_address_is() {
    assert_eq!(
        address_of("https://api.stripe.com/v1/charges", true),
        host("api.stripe.com")
    );
    assert_eq!(
        address_of("https://api.nasa.gov/planetary/apod?date=", false),
        host("api.nasa.gov")
    );
    assert_eq!(address_of("https://", true), Address::None);
    assert_eq!(address_of("see https://docs.acme.dev", true), Address::None);
    assert_eq!(
        address_of("postgres://user:pw@db.acme.dev/app", true),
        Address::None
    );
    assert_eq!(address_of("https://", false), Address::NotFixed);
}

#[test]
fn each_scheme_in_any_case() {
    for scheme in ["http", "https", "ws", "wss", "HTTPS", "Wss"] {
        assert_eq!(
            address_of(&format!("{scheme}://api.acme.dev"), true),
            host("api.acme.dev"),
            "{scheme}"
        );
    }
    for scheme in ["ftp", "mysql", "redis", "libsql", "amqp", "mongodb"] {
        assert_eq!(
            address_of(&format!("{scheme}://api.acme.dev"), true),
            Address::None
        );
    }
}

#[test]
fn a_user_a_port_and_capitals_are_cut() {
    assert_eq!(
        address_of("https://user:pw@API.Acme.dev:8443/x#y", true),
        host("api.acme.dev")
    );
    assert_eq!(
        address_of("https://api.acme.dev?q=1", true),
        host("api.acme.dev")
    );
    assert_eq!(
        address_of("https://api.acme.dev#top", true),
        host("api.acme.dev")
    );
}

#[test]
fn a_substitution_in_the_host_is_not_fixed() {
    assert_eq!(address_of("https://", false), Address::NotFixed);
    assert_eq!(address_of("https://api.", false), Address::NotFixed);
    assert_eq!(address_of("https://api", false), Address::NotFixed);
    assert_eq!(
        address_of("https://api.acme.dev:", false),
        Address::NotFixed
    );
    assert_eq!(
        address_of("https://api.acme.dev", false),
        host("api.acme.dev")
    );
    assert_eq!(
        address_of("https://api.acme.dev/", false),
        host("api.acme.dev")
    );
}

#[test]
fn a_host_that_is_never_a_service_by_its_form() {
    for text in [
        "http://localhost:8025/api",
        "http://app.localhost",
        "http://127.0.0.1/x",
        "http://10.0.0.5/x",
        "http://[::1]:8080/",
        "http://mailpit:8025",
        "http://api:8080",
    ] {
        assert_eq!(address_of(text, true), Address::None, "{text}");
    }
}

#[test]
fn the_reserved_names() {
    for name in [
        "shop.test",
        "a.example",
        "x.invalid",
        "printer.local",
        "db.internal",
        "example.com",
        "shop.example.com",
        "example.net",
        "a.b.example.org",
    ] {
        assert!(is_reserved(name), "{name}");
    }
    for name in ["acme.dev", "myexample.com", "example.com.au", "testing.dev"] {
        assert!(!is_reserved(name), "{name}");
    }
}
