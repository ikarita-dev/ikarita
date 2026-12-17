//! The paths of the pages of kinds that the core does not know (D204).

use ikarita_model::{PartKind, Role};

use super::{part, paths};

/// The kinds of a later reader: an app has the folder of its kind, and
/// each other role has one folder (09a, "The path of each role").
#[test]
fn the_paths_of_the_kinds_of_a_later_reader() {
    const APP: PartKind = PartKind::new("ruby-app", Role::App, "Rails app");
    const CLASS: PartKind = PartKind::new("ruby-class", Role::Inside, "class");
    const TABLES: PartKind = PartKind::new("postgres", Role::Data, "PostgreSQL");
    const SERVICE: PartKind = PartKind::new("gem-service", Role::Outside, "service");
    const CRON: PartKind = PartKind::new("cron", Role::Job, "cron job");
    let app = Some("ruby-app:web/my-shop");
    let parts = [
        part("ruby-app:web/my-shop", &APP, "my-shop", None),
        part("ruby-class:web/my-shop/order.rb", &CLASS, "order.rb", app),
        part("postgres:web/my-shop", &TABLES, "main", None),
        part("gem-service:stripe", &SERVICE, "stripe", None),
        part("cron:web/jobs.yml", &CRON, "nightly", None),
        part("cron:api/jobs.yml", &CRON, "nightly", None),
    ];
    let pages: Vec<String> = paths(&parts).into_iter().map(|(_, page)| page).collect();
    assert_eq!(
        pages,
        [
            "ruby-app/web-my~2dshop.md",
            "ruby-app/web-my~2dshop/order~2erb.md",
            "data-store/postgres-@web-my~2dshop.md",
            "outside-service/gem-service-stripe.md",
            "job/cron-@web-jobs~2eyml.md",
            "job/cron-@api-jobs~2eyml.md",
        ]
    );
}
