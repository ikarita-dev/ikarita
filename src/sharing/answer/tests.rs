use super::{Created, created, failed};
use crate::sharing::address::Address;
use crate::sharing::client::{Answer, Failure};

fn address() -> Address {
    Address::parse("https://share.example").expect("an address")
}

fn answer(status: u16, body: &str) -> Answer {
    Answer {
        status,
        retry_after: None,
        body: body.as_bytes().to_vec(),
    }
}

const ID: &str = "3q2-7wAAAAC-ASNFZ4mrzQ";

fn body(id: &str, url: &str) -> String {
    format!(
        r#"{{"id":"{id}","url":"{url}","created":"2026-12-13T08:15:42Z","expires":"2027-01-12T08:15:42Z","bytes":49}}"#
    )
}

fn code(result: Result<Created, crate::errors::ErrorMessage>) -> &'static str {
    result.expect_err("an error").code
}

#[test]
fn a_created_share() {
    let url = format!("https://share.example/s/{ID}");
    let made = created(&address(), &answer(201, &body(ID, &url)), "1.0.0", 49).expect("a share");
    assert_eq!(made.id, ID);
    assert_eq!(made.url, url);
    assert_eq!(made.expires, "2027-01-12T08:15:42Z");
}

#[test]
fn a_wrong_answer_is_share_answer() {
    let good = format!("https://share.example/s/{ID}");
    for (status, text) in [
        (201, body("short", "https://share.example/s/short")),
        (201, body(ID, &format!("https://other.example/s/{ID}"))),
        (201, body(ID, &format!("https://share.example/s/{ID}/"))),
        (201, body(ID, &good).replace("2027-01-12T08:15:42Z", "soon")),
        (201, "<html></html>".to_owned()),
        (200, body(ID, &good)),
        (302, String::new()),
        (500, "<html>error</html>".to_owned()),
    ] {
        let result = created(&address(), &answer(status, &text), "1.0.0", 49);
        assert_eq!(code(result), "share-answer", "{status} {text}");
    }
}

#[test]
fn the_errors_of_the_api() {
    let error = |code: &str| format!(r#"{{"error":{{"code":"{code}","message":"The text."}}}}"#);
    let run = |status: u16, text: &str| created(&address(), &answer(status, text), "1.0.0", 49);
    assert_eq!(code(run(413, "")), "too-large");
    assert_eq!(code(run(422, &error("version-unknown"))), "version-unknown");
    assert_eq!(code(run(429, "")), "too-many-requests");
    let refused = run(400, &error("bad-days")).expect_err("an error");
    assert_eq!(refused.code, "share-refused");
    assert_eq!(
        refused.message,
        "the share service refused the map: The text. (bad-days)."
    );
    assert_eq!(code(run(422, &error("other"))), "share-refused");
    let mut slow = answer(429, "");
    slow.retry_after = Some("17".to_owned());
    let waited = created(&address(), &slow, "1.0.0", 49).expect_err("an error");
    assert!(
        waited.message.contains("Wait 17 seconds"),
        "{}",
        waited.message
    );
    let message = code(Err(failed(&address(), &Failure::Timeout)));
    assert_eq!(message, "share-timeout");
}
