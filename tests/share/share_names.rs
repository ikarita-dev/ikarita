//! The names in a share (14a, "What a snapshot must never hold", 7): the
//! repositories of `no_commit`, with the bytes before the lock.

use serde_json::Value;

use super::fake::{Fake, Reply, seen};
use super::service::Service;
use super::tool::{key_of, link_parts, run};
use crate::no_commit::APPS;

/// The shares that the service takes from one address in a minute
/// (`POST_LIMIT` in share-service/wrangler.toml).
const POSTS: usize = 5;

/// The bytes before the lock name no file that is in no commit (14a, 7;
/// D780), except the code that is a part.
#[test]
fn a_share_names_no_file_that_is_in_no_commit() {
    // One address can send POSTS shares in a minute, so each group of apps has
    // a service of its own.
    for apps in APPS.chunks(POSTS) {
        let service = Service::start();
        let proxy = Fake::start(Reply::Forward(service.port));
        let address = proxy.origin();
        for app in apps {
            let repo = app.repo();
            let args = [
                "share",
                "--since",
                "HEAD~1",
                "--service",
                &address,
                "--json",
            ];
            let ran = run(&repo, &args);
            assert_eq!(ran.code, Some(0), "{ran:?}");
            let result: Value = serde_json::from_str(&ran.stdout).expect("JSON");
            let result = result["share"].clone();
            let (_, key, _) = link_parts(result["link"].as_str().expect("a link"));
            let requests = proxy.requests();
            let request = seen(requests.last().expect("a request"));
            let plain =
                ikarita_share::unlock(&request.body, &key_of(&key)).expect("the key opens it");
            app.check(&String::from_utf8(plain).expect("UTF-8"));
        }
    }
}
