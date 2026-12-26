use ikarita_model::LeftOutReason;

use super::{Plan, reason};

fn rails(path: &str) -> Plan {
    reason(
        ".",
        path,
        "Rails app",
        &["assets".to_owned(), "mail".to_owned()],
    )
}

#[test]
fn a_rails_app_keeps_the_folders_that_rails_loads() {
    for path in [
        "app/models/order.rb",
        "app/models/concerns/priceable.rb",
        "app/services/billing/refund.rb",
        "app/components/card.rb",
        "app/controllers/test_notifications_controller.rb",
        "lib/tax_table.rb",
        "lib/pdf/writer.rb",
    ] {
        assert_eq!(rails(path), Plan::Kept, "{path}");
    }
    for path in [
        "app/views/orders/show.rb",
        "app/javascript/x.rb",
        "app/assets/x.rb",
        "app/helper.rb",
        "lib/tasks/x.rb",
        "lib/assets/x.rb",
        "lib/mail/x.rb",
        "other/x.rb",
    ] {
        assert_eq!(rails(path), Plan::Outside, "{path}");
    }
}

#[test]
fn each_reason_of_a_left_out_file() {
    let left = |path| match rails(path) {
        Plan::Left(reason) => Some(reason),
        _ => None,
    };
    assert_eq!(
        left("test/models/order_test.rb"),
        Some(LeftOutReason::Tests)
    );
    assert_eq!(left("app/models/order_spec.rb"), Some(LeftOutReason::Tests));
    assert_eq!(left("spec/factories/x.rb"), Some(LeftOutReason::Tests));
    assert_eq!(left("lib/test_order.rb"), Some(LeftOutReason::Tests));
    assert_eq!(left("db/migrate/1_create.rb"), Some(LeftOutReason::Scripts));
    assert_eq!(left("db/schema.rb"), Some(LeftOutReason::Scripts));
    assert_eq!(left("bin/setup.rb"), Some(LeftOutReason::Scripts));
    assert_eq!(
        left("lib/generators/x/x_generator.rb"),
        Some(LeftOutReason::Scripts)
    );
    assert_eq!(
        left("lib/generators/x/templates/initializer.rb"),
        Some(LeftOutReason::Generated)
    );
    assert_eq!(
        left("config/initializers/stripe.rb"),
        Some(LeftOutReason::Configuration)
    );
    assert_eq!(left("tmp/cache/x.rb"), Some(LeftOutReason::Built));
    assert_eq!(
        left("HomebrewFormula/shop.rb"),
        Some(LeftOutReason::Packaging)
    );
    assert_eq!(left("Formula/tool.rb"), Some(LeftOutReason::Packaging));
    assert_eq!(left("examples/demo.rb"), Some(LeftOutReason::Examples));
    assert_eq!(left("vendor/bundle/x.rb"), Some(LeftOutReason::ThirdParty));
}

#[test]
fn a_gem_keeps_lib_and_a_rack_app_keeps_each_file() {
    assert_eq!(reason("g", "g/lib/g.rb", "gem", &[]), Plan::Kept);
    assert_eq!(reason("g", "g/tools/x.rb", "gem", &[]), Plan::Outside);
    assert_eq!(reason(".", "app.rb", "Sinatra app", &[]), Plan::Kept);
    assert_eq!(
        reason(".", "config/puma.rb", "Rack app", &[]),
        Plan::Left(LeftOutReason::Configuration)
    );
    assert_eq!(reason(".", "config/x.rb", "Ruby program", &[]), Plan::Kept);
    assert_eq!(
        reason(".", "db/x.rb", "Ruby program", &[]),
        Plan::Kept,
        "db/ is a folder of scripts only in a Rails app"
    );
}
