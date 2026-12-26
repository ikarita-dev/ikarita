use ikarita_model::ParseServer as _;

use super::{Kind, LIMIT, RbFiles, RbServer, Read};

fn content(kind: Kind, bytes: &[u8]) -> Read {
    let mut server = RbServer::new(".".into());
    server.content("x.rb", kind, bytes).0.expect("a reply")
}

#[test]
fn a_file_over_a_limit_or_not_utf8_is_refused() {
    let large = vec![b'a'; usize::try_from(LIMIT).expect("size") + 1];
    assert_eq!(content(Kind::Code, &large), Read::Refused);
    assert_eq!(content(Kind::Gemfile, &[0xFF, 0xFE]), Read::Refused);
    let tokens = "a;\n".repeat(200_000);
    assert_eq!(content(Kind::Code, tokens.as_bytes()), Read::Refused);
}

#[test]
fn a_minified_or_generated_file_is_marked() {
    let long = format!("x = \"{}\"\n", "a".repeat(6_000));
    assert_eq!(content(Kind::Code, long.as_bytes()), Read::Minified);
    let schema = "# This file is auto-generated from the current state of the database.\nActiveRecord::Schema.define { }\n";
    assert!(matches!(
        content(Kind::Code, schema.as_bytes()),
        Read::Code {
            generated: true,
            ..
        }
    ));
}

#[test]
fn a_bad_request_or_a_missing_file_gives_an_error() {
    let mut server = RbServer::new("/nonexistent-folder-of-ikarita".into());
    let served = server.serve(br#"{"files":[["a.rb","Code"]]}"#);
    let reply: Result<Vec<Read>, super::Failure> =
        serde_json::from_slice(&served.reply).expect("a reply");
    assert!(matches!(reply, Err(super::Failure::ReadFailed { .. })));
    let served = server.serve(b"not json");
    let reply: Result<Vec<Read>, super::Failure> =
        serde_json::from_slice(&served.reply).expect("a reply");
    assert!(matches!(reply, Err(super::Failure::Internal { .. })));
}

#[test]
fn each_file_is_parsed_once_and_kept() {
    let mut files = RbFiles::in_memory(&[("a.rb", "class A; end\n")]);
    assert!(files.read("a.rb", Kind::Code).is_ok());
    assert_eq!(files.code("a.rb").map(|f| f.decls.len()), Some(1));
    assert_eq!(files.code("b.rb"), None);
}
