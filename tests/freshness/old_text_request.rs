//! D760 for the path of a request (33a): the templates, the settings and
//! the routes of CakePHP and Laravel become parts, so their files leave the
//! App and its folders. The maps of `testdata/older-maps/` are the ones
//! that `0.1.0-alpha.26` wrote of two examples, with a text for each part.
//! After the update no text says that its code changed.

use std::path::Path;

use super::setup::set_version;
use super::support::{Fresh, line_with};

#[test]
fn no_text_becomes_old_when_the_map_shows_the_path_of_a_request() {
    for (example, new_part) in [
        ("php-laravel-shop", "php-app/@root/resources/views.md"),
        ("php-cakephp-library", "php-app/@root/templates/+b+ooks.md"),
    ] {
        let fresh = Fresh::of(example);
        let older = format!("testdata/older-maps/{example}-alpha-26");
        fresh
            .repo
            .copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join(older));
        set_version(&fresh, "0.1.0-alpha.1");
        fresh.repo.commit_all();
        let ran = fresh.tool(&["map"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        line_with(&ran.stderr, "new code hash");
        let pages = fresh.repo.map_folder();
        assert!(
            pages.keys().any(|path| path.ends_with(new_part)),
            "{pages:?}"
        );
        for (path, bytes) in &pages {
            let page = String::from_utf8_lossy(bytes);
            assert!(
                !page.contains("The code changed after"),
                "{example}: {path}"
            );
        }
        // The committed map has a folder `resources/views/` of its own: it
        // is no folder of templates, and the map stays the same.
        fresh.repo.commit_all();
        let ran = fresh.tool(&["check"]);
        assert_eq!(ran.code, Some(0), "{example}: {ran:?}");
        let stale = fresh.tool(&["describe", "--stale"]);
        line_with(&stale.stdout, "no code changed after its description");
    }
}
