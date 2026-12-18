//! The levels, the neighbours and home of 07b on the real map of
//! `example-shop`, and the time of the levels, the neighbours, the change
//! and the impact on `example-fleet`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ikarita_core::impact::impact;
use ikarita_core::{CoreMap, LevelFacts, change, home_open, levels, neighbours};
use ikarita_model::Reader;

use super::harness::map_of;

fn map(name: &str) -> CoreMap {
    let repo: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name)
        .join("repo");
    let readers = ikarita::readers::readers(None);
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    map_of(&repo, &readers).unwrap_or_else(|error| panic!("{name} is mapped: {error}"))
}

#[test]
fn level_1_neighbours_and_home_of_example_shop_follow_07b() {
    let shop = map("example-shop");
    let all = levels(&shop.map, None);
    assert_eq!(
        all[0].facts,
        LevelFacts {
            parts: 9,
            relations: 12,
            outside: 0,
            no_description: 1,
        }
    );
    let api_core = all[0]
        .lines
        .iter()
        .find(|line| {
            line.from.as_str() == "crate:shop-api" && line.to.as_str() == "crate:shop-core"
        })
        .expect("the line shop-api -> shop-core");
    assert!(api_core.exact && api_core.direct.is_some());
    assert_eq!(api_core.inside_count, 4);
    assert_eq!(home_open(&shop.map), None);
    let all = neighbours(&shop.map);
    let row = |part: &str| {
        let item = all
            .iter()
            .find(|item| item.part.as_str() == part)
            .expect("the part");
        let names = |list: &[ikarita_core::Neighbour]| {
            list.iter()
                .map(|item| item.part.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        };
        (
            names(&item.uses),
            item.indirect_uses,
            names(&item.used_by),
            item.indirect_used_by,
        )
    };
    assert_eq!(
        row("crate:shop-store"),
        (
            "crate:shop-core d1:shop-production r2:shop-files".to_owned(),
            0,
            "crate:shop-admin crate:shop-api crate:shop-cli".to_owned(),
            0
        )
    );
    assert_eq!(
        row("crate:shop-core"),
        (
            String::new(),
            0,
            "crate:shop-admin crate:shop-api crate:shop-cli crate:shop-notify crate:shop-store"
                .to_owned(),
            0
        )
    );
    assert_eq!(
        row("d1:shop-production"),
        (String::new(), 0, "crate:shop-store".to_owned(), 3)
    );
    assert_eq!(
        row("r2:shop-files"),
        (
            String::new(),
            0,
            "crate:shop-api crate:shop-store".to_owned(),
            2
        )
    );
}

/// A bound far above the time on a laptop (about 15 ms in a debug build),
/// so that the test
/// finds a step that grows too fast and is never flaky.
const LIMIT: Duration = Duration::from_secs(2);

#[test]
fn the_levels_the_change_and_the_impact_of_example_fleet_are_fast() {
    let now = map("example-fleet");
    let before = map("example-fleet-before");
    let started = Instant::now();
    let all = levels(&now.map, Some(&before.map));
    let found = neighbours(&now.map);
    let data = change(&now, &before);
    let marks = impact(&levels(&now.map, None));
    let took = started.elapsed();
    eprintln!("example-fleet: levels, neighbours, change and impact took {took:?}");
    assert!(took < LIMIT, "it took {took:?}");
    assert_eq!(all[0].facts.parts, 31);
    assert_eq!(all[0].facts.relations, 140);
    assert_eq!(found.len(), 154);
    assert_eq!(data.levels.len(), all.len());
    assert_eq!(marks.len(), levels(&now.map, None).len());
}
