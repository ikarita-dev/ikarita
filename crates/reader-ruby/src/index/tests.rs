use super::{Index, path_name, roots, underscore};

fn rails_index(files: &[(&str, &[&str])]) -> Index {
    let kept: Vec<&str> = files.iter().map(|(path, _)| *path).collect();
    let roots = roots(".", true, false, &kept);
    let mut index = Index::default();
    for (path, declared) in files {
        index.add_path(&roots, path);
        for name in *declared {
            index.add_declared(name, path);
        }
    }
    index
}

fn nesting(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn the_name_of_a_path_comes_from_its_deepest_root() {
    let kept = ["app/models/order.rb", "app/models/concerns/priceable.rb"];
    let roots = roots(".", true, false, &kept);
    assert_eq!(
        path_name(&roots, "app/models/concerns/priceable.rb"),
        Some(vec!["priceable"])
    );
    assert_eq!(
        path_name(&roots, "app/services/billing/refund.rb"),
        None,
        "app/services holds no kept file here"
    );
    assert_eq!(
        path_name(&roots, "lib/tax_table.rb"),
        Some(vec!["tax_table"])
    );
    let roots = super::roots(".", false, false, &[]);
    assert_eq!(path_name(&roots, "lib/prices.rb"), Some(vec!["prices"]));
    assert_eq!(path_name(&roots, "app.rb"), Some(vec!["app"]));
}

#[test]
fn snake_case_as_rails_writes_it() {
    assert_eq!(underscore("HTTPClient"), "http_client");
    assert_eq!(underscore("OrdersController"), "orders_controller");
    assert_eq!(underscore("S3Upload"), "s3_upload");
    assert_eq!(underscore("Order"), "order");
}

#[test]
fn the_nesting_wins_over_the_top_and_the_longest_start_with_an_owner_counts() {
    let index = rails_index(&[
        ("app/models/order.rb", &["Order"]),
        (
            "app/services/billing/order.rb",
            &["Billing", "Billing::Order"],
        ),
        (
            "app/services/billing/refund.rb",
            &["Billing", "Billing::Refund"],
        ),
        ("app/services/http_client.rb", &["HTTPClient"]),
    ]);
    let refund = nesting(&["Billing::Refund", "Billing"]);
    assert_eq!(
        index.resolve("Order", &refund),
        Some("app/services/billing/order.rb")
    );
    assert_eq!(
        index.resolve("::Order", &refund),
        Some("app/models/order.rb")
    );
    assert_eq!(
        index.resolve("Order", &nesting(&["Billing::Refund"])),
        Some("app/models/order.rb")
    );
    assert_eq!(
        index.resolve("Billing::Refund::Error", &[]),
        Some("app/services/billing/refund.rb")
    );
    assert_eq!(
        index.resolve("HTTPClient", &[]),
        Some("app/services/http_client.rb")
    );
    assert_eq!(
        index.resolve("HttpClient", &[]),
        Some("app/services/http_client.rb")
    );
    assert_eq!(index.resolve("Stripe", &[]), None);
    assert_eq!(
        index.resolve("Billing", &[]),
        None,
        "a namespace with no file"
    );
}

#[test]
fn two_matching_names_need_the_snake_case_form() {
    let index = rails_index(&[
        ("app/models/foo_bar.rb", &[]),
        ("app/models/foobar.rb", &[]),
    ]);
    assert_eq!(index.resolve("FooBar", &[]), Some("app/models/foo_bar.rb"));
    assert_eq!(index.resolve("Foobar", &[]), Some("app/models/foobar.rb"));
    assert_eq!(index.resolve("FOOBAR", &[]), Some("app/models/foobar.rb"));
    assert_eq!(index.resolve("FOObar", &[]), None);
}

#[test]
fn a_name_that_many_files_declare_has_no_owner() {
    let index = rails_index(&[
        ("app/models/a.rb", &["Admin", "A"]),
        ("app/models/b.rb", &["Admin", "B"]),
        ("lib/other.rb", &["Other", "Helper"]),
    ]);
    assert_eq!(index.resolve("Admin", &[]), None);
    assert_eq!(index.resolve("Helper", &[]), Some("lib/other.rb"));
}
