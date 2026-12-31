//! The pictures of the folders of a Go app (33i, "Go"): a module with a
//! package for each driver of a database, a router type of its own, a helper
//! of the tests and a package that many other ones import.

use ikarita_core::{Item, Look};

use super::request_rust::{head, of, pictures, rows};

const EXAMPLE: &str = "go-request-packages";

/// The left and the right side of the picture of a package.
fn sides(open: &str) -> (Vec<Item>, Vec<Item>, String) {
    let all = pictures(EXAMPLE);
    let (level, places) = of(&all, open);
    let inside = level.request.as_ref().and_then(|own| own.inside.as_ref());
    let inside = inside.expect("the sides");
    (
        inside.left.clone(),
        inside.right.clone(),
        head(places).to_owned(),
    )
}

#[test]
fn each_database_that_a_go_package_reaches_has_its_row_and_its_box() {
    let (_, right, head) = sides("go-package:internal/server");
    // The server of the tests has two URLs more: they are not of the app.
    assert_eq!(
        head,
        "Go package internal/server · 3 URLs, some can be missing · 4 inside"
    );
    let store = &right[0];
    assert_eq!(store.look, Look::Frame);
    // `sqlite.go` does not import the driver: another file of its package does.
    assert_eq!(
        rows(&store.items),
        [
            "db/mysql/mysql.go | asks the database",
            "db/postgres/postgres.go | asks the database",
            "db/sqlite/sqlite.go | package asks SQLite",
            "beds.go | reads 2 tables",
            "harvests.go | reads harvests",
            "plants.go | reads plants",
        ]
    );
    assert_eq!(store.text.as_deref(), Some("9 of 12 used here"));
    // Only the helper of the tests uses this package.
    assert!(right.iter().all(|item| item.name != "internal/mail/"));
    let all = pictures(EXAMPLE);
    let (level, _) = of(&all, "go-package:internal/server");
    let boxes: Vec<&str> = level.boxes.iter().map(|own| own.part.as_str()).collect();
    for name in ["mysql", "postgresql", "sqlite"] {
        assert!(
            boxes.contains(&format!("database:{name}").as_str()),
            "{name}"
        );
    }
    let helper = level.request.as_ref().expect("the rows").items.last();
    let helper = helper.expect("a row");
    assert_eq!(
        (helper.name.as_str(), helper.look),
        ("servertest/", Look::Small)
    );
}

#[test]
fn a_go_package_with_a_router_type_of_the_app_says_that_its_urls_are_not_read() {
    let all = pictures(EXAMPLE);
    let (level, places) = of(&all, "go-package:internal/admin");
    assert_eq!(
        head(places),
        "Go package internal/admin · URLs are not read · 3 inside"
    );
    assert_eq!(
        rows(&level.request.as_ref().expect("the rows").items),
        [
            "routes.go | URLs are not read",
            "beds.go | uses store/",
            "plants.go | uses store/",
        ]
    );
}

#[test]
fn many_packages_that_import_one_are_rows_and_one_box_for_the_others() {
    let (left, _, _) = sides("go-package:internal/clock");
    let left = rows(&left);
    assert_eq!(left.len(), 16, "{left:?}");
    assert_eq!(left[0], "internal/ | 5 more packages use it");
    assert_eq!(left[1], "internal/server/ | 2 files use it");
}
