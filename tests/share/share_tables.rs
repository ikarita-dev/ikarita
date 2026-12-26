//! What only the local server gives is never in a share (36b, D966).

use serde_json::Value;

use super::fake::{Fake, Reply, seen};
use super::service::Service;
use super::tool::{key_of, link_parts, run};
use crate::harness::TestRepo;

/// A comment of a migration can name a customer: the local page shows it, and
/// a share never holds it (36b, D966).
#[test]
fn a_share_has_no_place_and_no_words_of_a_table_and_no_difference() {
    let service = Service::start();
    let proxy = Fake::start(Reply::Forward(service.port));
    let repo = TestRepo::with_example("rust-request-library");
    let tables = repo.read("migrations/0001_books.sql");
    let words = "-- What a member must read.\nCREATE TABLE notices (up bigint REFERENCES books, ";
    repo.write(
        "migrations/0001_books.sql",
        &tables.replace("CREATE TABLE notices (", words),
    );
    repo.commit_all();
    let address = proxy.origin();
    let since = [
        "share",
        "--since",
        "HEAD~1",
        "--service",
        &address,
        "--json",
    ];
    let ran = run(&repo, &since);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let link = serde_json::from_str::<Value>(&ran.stdout).expect("JSON");
    let link = link["share"]["link"].as_str().expect("a link");
    let (_, key, _) = link_parts(link);
    let sent = &proxy.requests()[0];
    let plain = ikarita_share::unlock(&seen(sent).body, &key_of(&key)).expect("the key opens it");
    let plain = String::from_utf8(plain).expect("UTF-8");
    assert!(plain.contains("notices"));
    for own in [
        "must read",
        "inDatabase",
        "LIMIT 20",
        "foreignKeys",
        "sameWay",
        "noLonger",
    ] {
        assert!(!plain.contains(own), "{own}");
    }
}
