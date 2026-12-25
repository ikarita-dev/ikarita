//! The open folder at the top of a picture (33c, D839).

use std::collections::BTreeSet;

use ikarita_model::StableName;

use super::super::{BoxPlace, LevelPlaces, checks, places};
use crate::levels::{Band, Holder, LevelPicture, PathBox, PictureBox, PictureLine};
use crate::tree::TopFolder;

const OPEN: &str = "crate:shop";

/// A crate with `src/` around its modules: a user of the modules and a
/// folder that they use are beside it, and one module is removed.
fn picture(removed: bool) -> LevelPicture {
    let stable = StableName::from_text;
    let mut held = vec!["module:shop::orders", "module:shop::stock"];
    if removed {
        held.push("module:shop::old");
    }
    let item = |part: &&str| PictureBox {
        part: stable(part),
        band: Band::Code,
        removed: part.ends_with("old"),
        outside: false,
    };
    let line = |(from, to): (&str, &str)| PictureLine {
        from: stable(from),
        to: stable(to),
        removed: false,
    };
    LevelPicture {
        flow: None,
        open: Some(stable(OPEN)),
        boxes: held
            .iter()
            .chain(&["bin:shop", "static-folder:static"])
            .map(item)
            .collect(),
        lines: [
            ("bin:shop", "module:shop::orders"),
            ("module:shop::orders", "module:shop::stock"),
            ("module:shop::orders", "static-folder:static"),
        ]
        .map(line)
        .into(),
        path: vec![PathBox {
            name: Some(stable(OPEN)),
            text: "shop".to_owned(),
        }],
        head: Some("crate shop · 4 inside".to_owned()),
        outside: Vec::new(),
        request: None,
        quiet: Vec::new(),
        holder: Some(Holder {
            folder: TopFolder {
                path: "src".to_owned(),
                name: "src/".to_owned(),
                text: "2 parts inside".to_owned(),
                is_counted: true,
                part: None,
            },
            parts: held
                .iter()
                .map(|name| stable(name))
                .collect::<BTreeSet<_>>(),
        }),
    }
}

fn place<'a>(placed: &'a LevelPlaces, part: &str) -> &'a BoxPlace {
    let mut boxes = placed.boxes.iter();
    boxes
        .find(|item| item.part.as_str() == part)
        .unwrap_or_else(|| panic!("no box {part}"))
}

fn is_in(placed: &LevelPlaces, part: &str) -> bool {
    let (item, frame) = (place(placed, part), place(placed, "dir:src"));
    let (top, height) = (frame.y.value(), frame.height.value());
    item.y > frame.y && item.y.value() < top + height && item.x > frame.x
}

#[test]
fn the_open_folder_holds_its_parts_and_no_other_one() {
    let placed = places(&picture(false));
    assert_eq!(checks::problems(&placed), Vec::<String>::new());
    assert_eq!(place(&placed, "dir:src").name.as_deref(), Some("src/"));
    assert!(is_in(&placed, "module:shop::orders") && is_in(&placed, "module:shop::stock"));
    // The user is above the folder, and what the parts use is below it.
    let y = |part: &str| place(&placed, part).y;
    assert!(y("bin:shop") < y("dir:src"));
    assert!(y("module:shop::stock") < y("static-folder:static"));
    assert!(!is_in(&placed, "static-folder:static"));
}

#[test]
fn a_removed_part_stays_in_its_folder_and_only_in_the_change_view() {
    let placed = places(&picture(true));
    assert_eq!(checks::problems(&placed), Vec::<String>::new());
    assert!(is_in(&placed, "module:shop::old"));
    let now = placed.now.as_deref().expect("places of now");
    let height = |placed: &LevelPlaces| place(placed, "dir:src").height;
    assert!(height(now) < height(&placed));
    assert_eq!(height(now), height(&places(&picture(false))));
}
