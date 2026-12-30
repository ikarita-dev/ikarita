//! "Which addresses must I check after a change of this file?" (33b, "The
//! tests", release C): the routes that reach each file of the example, as
//! a person reads them in the code. A route with `~` is approximate.

use std::collections::BTreeMap;
use std::fs;

use serde_json::Value;

use super::harness::TestRepo;

fn snapshot_of(example: &str) -> Value {
    let repo = TestRepo::with_example(example);
    let ran = repo.run(&["open", "--out", "../tmp/map.html"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let start = page.find("-data\">").expect("the data block") + "-data\">".len();
    let end = start + page[start..].find("</script>").expect("its end");
    serde_json::from_str(&page[start..end]).expect("the snapshot")
}

/// The addresses of each file, sorted.
fn reached(snapshot: &Value) -> BTreeMap<String, String> {
    let parts = snapshot["now"]["parts"].as_array().expect("the parts");
    let entries = parts
        .iter()
        .flat_map(|part| part["entryPoints"].as_array().expect("entry points"));
    let routes: Vec<&str> = entries
        .filter(|entry| entry["interface"] == "rest")
        .map(|entry| entry["label"].as_str().expect("a label"))
        .map(|label| label.split_once(' ').expect("a method").1)
        .collect();
    let numbers = |runs: &Value| -> Vec<usize> {
        let runs: Vec<usize> = serde_json::from_value(runs.clone()).expect("numbers");
        runs.chunks(2).flat_map(|run| run[0]..=run[1]).collect()
    };
    let files = snapshot["reach"].as_array().expect("the reached files");
    files
        .iter()
        .map(|row| {
            let (path, both) = (row[0].as_str().expect("a path"), &row[1]);
            let sure = numbers(&both[0])
                .into_iter()
                .map(|at| routes[at].to_owned());
            let other = numbers(&both[1])
                .into_iter()
                .map(|at| format!("~{}", routes[at]));
            let mut all: Vec<String> = sure.chain(other).collect();
            all.sort();
            (path.to_owned(), all.join(" "))
        })
        .collect()
}

#[test]
fn each_file_of_a_cakephp_app_names_the_pages_to_check() {
    let found = reached(&snapshot_of("php-cakephp-pages"));
    let pages = "/ /books /books/{id} /books/{id}/lend";
    for (file, routes) in [
        // An element of two templates.
        (
            "templates/element/loans.php",
            "/books/{id} /books/{id}/lend /members/{id}",
        ),
        ("templates/element/book_row.php", pages),
        // A page that a second method shows by its name.
        ("templates/Books/view.php", "/books/{id} /books/{id}/lend"),
        // No code names the layout: the label has none, the staff its own.
        (
            "templates/layout/default.php",
            "/ /books /books/{id} /books/{id}/lend /members /members/{id} /notes",
        ),
        ("templates/Admin/layout/default.php", "/admin/reports"),
        (
            "webroot/css/main.css",
            "/ /books /books/{id} /books/{id}/lend /members /members/{id} /notes",
        ),
        // Only the methods that use the table; one uses it in a service.
        (
            "src/Model/Table/LoansTable.php",
            "/admin/reports /books/{id} /books/{id}/lend /members/{id}",
        ),
        // Through a private method.
        (
            "src/Model/Table/BooksTable.php",
            "/ /books /books/{id} /books/{id}/label /books/{id}/lend",
        ),
        // The property is set for each method, and one uses it.
        ("src/Service/Lender.php", "/books/{id}/lend"),
        ("config/app.php", "/books/{id}/lend"),
        ("src/Controller/NotesController.php", "/notes"),
    ] {
        assert_eq!(found.get(file).map(String::as_str), Some(routes), "{file}");
    }
    // The base class and the routes reach each address.
    for file in ["src/Controller/AppController.php", "config/routes.php"] {
        assert_eq!(found[file].split(' ').count(), 9, "{file}");
    }
    assert!(!found.contains_key("src/Application.php"));
}

#[test]
fn an_app_whose_requests_the_map_does_not_follow_has_no_pages_to_check() {
    for example in ["ruby-rails-shop", "php-symfony-desk", "python-flask-routes"] {
        assert!(snapshot_of(example).get("reach").is_none(), "{example}");
    }
}

/// A call goes to the class of its object, also through an interface with
/// one class; a function of a file of helpers is approximate.
#[test]
fn each_file_of_a_laravel_app_names_the_pages_to_check() {
    let found = reached(&snapshot_of("php-laravel-shop"));
    let (show, refund) = ("/orders/{order}", "/orders/{order}/refund");
    let both = format!("{show} {refund}");
    for (file, routes) in [
        ("resources/views/orders/show.blade.php", show),
        ("app/Models/Order.php", &both),
        ("app/Services/Billing/RefundOrder.php", refund),
        ("app/Services/Billing/Receipt.php", refund),
        ("app/Contracts/Gateway.php", refund),
        ("app/Services/Billing/StripeGateway.php", refund),
        ("app/helpers.php", "~/orders/{order}/refund"),
        ("routes/web.php", &both),
    ] {
        assert_eq!(found.get(file).map(String::as_str), Some(routes), "{file}");
    }
}

/// The README of the committed map says one time what the lists leave out,
/// and the page has the same words (33a).
#[test]
fn the_map_says_one_time_which_addresses_can_be_missing() {
    for (example, ways) in [
        ("php-cakephp-pages", "an association of another table"),
        (
            "php-laravel-shop",
            "a relation of another model, an event, a queue or a facade",
        ),
    ] {
        let words = format!("An address that uses it only through {ways} is not in this list.");
        let data = &snapshot_of(example)["notFollowed"];
        assert_eq!(data[0][2], words.as_str(), "{example}");
        assert_eq!(data.as_array().map(Vec::len), Some(1));
        let repo = TestRepo::with_example(example);
        assert_eq!(repo.run(&["map"]).code, Some(0));
        let files = repo.all_files().into_iter();
        let named: Vec<String> = files
            .filter(|(_, bytes)| String::from_utf8_lossy(bytes).contains(&words))
            .map(|(path, _)| path)
            .collect();
        assert_eq!(named.len(), 1, "{example}: {named:?}");
        assert!(named[0].ends_with("README.md"), "{example}: {named:?}");
    }
}

/// A route of a Rust app "can" use a file (33c): also a file that joins the
/// routers, a file of a library crate, a template and a file with SQL.
#[test]
fn each_file_of_an_axum_app_names_the_addresses_to_check() {
    let snapshot = snapshot_of("rust-request-library");
    assert_eq!(
        snapshot["canReach"],
        serde_json::json!(["crate:library-desk"])
    );
    let found = reached(&snapshot);
    for (file, routes) in [
        ("templates/parts/book_row.html", "/books /books/{id}"),
        ("templates/layout.html", "/books /books/{id} /members"),
        ("static/members.js", "/members"),
        ("src/clock.rs", "/books /members"),
        // Only an argument of the handlers names this type.
        ("src/session.rs", "/books /loans"),
        // Two types have the method, and the code chooses when it runs.
        ("src/notify.rs", "~/members/{id}/remind"),
        // It joins the routers of the books and answers no route itself.
        (
            "src/books/mod.rs",
            "/books /books /books/search /books/{id}",
        ),
        ("crates/ledger/src/change.rs", "/loans /loans/{id}"),
        ("crates/ledger/src/late.sql", "/admin/late"),
        ("queries/count_visits.sql", "/admin/visits"),
    ] {
        assert_eq!(found.get(file).map(String::as_str), Some(routes), "{file}");
    }
    assert_eq!(found["src/routes.rs"].split(' ').count(), 13);
    // A command shows the report, and no route does.
    assert!(!found.contains_key("src/report.rs"));
    let missed = snapshot["notFollowed"].as_array().expect("the sentences");
    assert_eq!(missed.len(), 2, "the app and its library crate");
}
