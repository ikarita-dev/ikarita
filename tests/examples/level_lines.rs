//! The lines of a level in the snapshot (14a, "The lines of a level in
//! the snapshot"): `levels[].data.lines` has no `from`, `to` or `removed`,
//! so the page matches it with `levels[].places.lines` by position. For
//! each level of `example-shop` and `example-fleet`, with and without
//! their `-before` example as the compared map, the two lists have the
//! same length and the same lines in the same order.

use std::path::{Path, PathBuf};

use ikarita::snapshot::Views;
use ikarita_core::{CoreMap, PartTree};
use ikarita_model::Reader;

use super::harness::map_of;

fn map(name: &str) -> CoreMap {
    let repo: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name)
        .join("repo");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    map_of(&repo, &readers).unwrap_or_else(|error| panic!("{name} is mapped: {error}"))
}

#[test]
fn the_lines_of_the_data_and_of_the_places_of_each_level_have_one_order() {
    for name in ["example-shop", "example-fleet"] {
        let now = map(name);
        let before = map(&format!("{name}-before"));
        for compared in [None, Some(&before)] {
            let views = Views::of(&now, compared, &[]);
            let places = views.places(&now, name, &PartTree::default());
            assert_eq!(views.levels.len(), places.len(), "{name}");
            let mut removed = 0;
            for (level, placed) in views.levels.iter().zip(&places) {
                let open = &level.open;
                assert_eq!(placed.open, level.open, "{name}");
                assert_eq!(level.lines.len(), placed.lines.len(), "{name} {open:?}");
                for (line, place) in level.lines.iter().zip(&placed.lines) {
                    assert_eq!(
                        (&line.from, &line.to, line.removed),
                        (&place.from, &place.to, place.removed),
                        "{name} {open:?}"
                    );
                    removed += usize::from(line.removed);
                }
            }
            // With the compared map, removed lines are in the lists too.
            assert_eq!(compared.is_some(), removed > 0, "{name}");
        }
    }
}
