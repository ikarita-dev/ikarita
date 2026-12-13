//! The neighbours of 07b on the parts and relations of `example-shop`.

use ikarita_model::FactKind;

use super::{Neighbours, neighbours};
use crate::tests::maps::{MapMaker, shop};

fn of<'a>(all: &'a [Neighbours], part: &str) -> &'a Neighbours {
    all.iter()
        .find(|item| item.part.as_str() == part)
        .unwrap_or_else(|| panic!("no neighbours of {part}"))
}

fn names(list: &[super::Neighbour]) -> Vec<&str> {
    list.iter().map(|item| item.part.as_str()).collect()
}

#[test]
fn the_neighbours_on_level_1_of_example_shop_follow_the_table_of_07b() {
    let all = neighbours(&shop().build());
    assert_eq!(all.len(), 31);
    let store = of(&all, "crate:shop-store");
    assert_eq!(
        names(&store.uses),
        ["crate:shop-core", "d1:shop-production", "r2:shop-files"]
    );
    assert_eq!(
        names(&store.used_by),
        ["crate:shop-admin", "crate:shop-api", "crate:shop-cli"]
    );
    assert_eq!((store.indirect_uses, store.indirect_used_by), (0, 0));
    let core = of(&all, "crate:shop-core");
    assert!(core.uses.is_empty());
    assert_eq!(
        names(&core.used_by),
        [
            "crate:shop-admin",
            "crate:shop-api",
            "crate:shop-cli",
            "crate:shop-notify",
            "crate:shop-store",
        ]
    );
    assert_eq!((core.indirect_uses, core.indirect_used_by), (0, 0));
    let d1 = of(&all, "d1:shop-production");
    assert!(d1.uses.is_empty());
    assert_eq!(names(&d1.used_by), ["crate:shop-store"]);
    assert_eq!((d1.indirect_uses, d1.indirect_used_by), (0, 3));
    let r2 = of(&all, "r2:shop-files");
    assert_eq!(names(&r2.used_by), ["crate:shop-api", "crate:shop-store"]);
    assert_eq!((r2.indirect_uses, r2.indirect_used_by), (0, 2));
    // The fields of the line, so that the card can say how it was found.
    let api = &store.used_by[1];
    assert!(api.exact);
    assert_eq!(api.inside_count, 1);
    assert!(api.direct.is_some());
    assert_eq!(d1.used_by[0].direct, None);
    assert_eq!(d1.used_by[0].inside_count, 3);
}

#[test]
fn the_neighbours_of_a_part_inside_come_from_its_own_level() {
    let all = neighbours(&shop().build());
    // routes is on the level of shop-api; its neighbours there include
    // outside boxes.
    let routes = of(&all, "module:shop-api::routes");
    assert_eq!(
        names(&routes.uses),
        [
            "crate:shop-core",
            "crate:shop-notify",
            "module:shop-api::auth",
            "module:shop-api::error",
            "module:shop-api::state",
            "r2:shop-files",
        ]
    );
    // state uses shop-store, an outside box of the level: one indirect
    // part.
    assert_eq!(routes.indirect_uses, 1);
    let orders = of(&all, "module:shop-api::routes::orders");
    assert_eq!(names(&orders.used_by), ["module:shop-api::routes::refunds"]);
}

#[test]
fn a_chain_and_a_cycle_give_the_indirect_counts() {
    let map = MapMaker::new()
        .tops(&["crate:a", "crate:b", "crate:c", "crate:d"])
        .uses("crate:a", "crate:b", FactKind::CargoDependency)
        .uses("crate:b", "crate:c", FactKind::CargoDependency)
        .uses("crate:c", "crate:d", FactKind::CargoDependency)
        .uses("crate:d", "crate:b", FactKind::Path)
        .build();
    let all = neighbours(&map);
    let a = of(&all, "crate:a");
    assert_eq!((a.uses.len(), a.indirect_uses), (1, 2));
    let b = of(&all, "crate:b");
    // b uses c (direct) and d (indirect); a and d use b directly, c
    // indirectly.
    assert_eq!((b.indirect_uses, b.indirect_used_by), (1, 1));
    assert_eq!(names(&b.used_by), ["crate:a", "crate:d"]);
}
