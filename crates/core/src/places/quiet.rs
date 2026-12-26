//! The quiet boxes of the top folders that have no part in the picture
//! (33a, D759): one block at the right in the frame, where no line passes,
//! in the order of the list "Parts", from the top of each column.

use super::aspect::{STAGE_HEIGHT, STAGE_WIDTH};
use super::{Decimal, FramePlace, LARGEST_FIT, LevelPlaces, MARGIN};
use crate::levels::LevelPicture;
use crate::tree::TopFolder;

/// The height of a quiet box: its name and its reason, each on one line.
pub(crate) const QUIET_HEIGHT: i32 = 42;
pub(crate) const QUIET_STEP: i32 = 50;
const GAP: i32 = 12;
/// The space above the first box (the head of the frame is there), below
/// the last one, and right of the block.
const TOP: i32 = 48;
const PAD: i32 = 24;
/// The widths: the least, the most of a name, the most for a long reason
/// (then it ends with `…`, as in the list), the folder sign with the sides,
/// and one character of the name and of the reason in tenths.
const LEAST: i32 = 120;
const MOST: i32 = 260;
const MOST_REASON: i32 = 156;
const SIDES: i32 = 46;
const NAME: i32 = 74;
const REASON: i32 = 68;
/// The start of the reason of a folder that is only a folder of the open App.
pub(crate) const PART_OF: &str = "part of the ";
/// Between the reason of a folder and the number of its URLs.
pub(crate) const BESIDE: &str = " · ";
/// The most for a reason with this number.
const MOST_BOTH: i32 = 300;

/// The places of the quiet boxes: they have one size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuietPlaces {
    pub width: Decimal,
    pub boxes: Vec<QuietPlace>,
}

/// The place of the box of one top folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuietPlace {
    pub path: String,
    pub x: Decimal,
    pub y: Decimal,
    /// The words of the box, when the row of the list has no reason (D773) or
    /// has more words than the box has room for (D874).
    pub inside: Option<String>,
}

impl QuietPlace {
    pub(crate) fn new(folder: &TopFolder, x: Decimal, y: Decimal, width: Decimal) -> Self {
        let first = folder.text.split_once(", ").map(|(first, _)| first);
        let needed = f64::from(wide(&folder.text, REASON) + SIDES);
        let first = first.filter(|_| needed > width.value());
        QuietPlace {
            path: folder.path.clone(),
            x,
            y,
            inside: match first {
                Some(first) => Some(first.to_owned()),
                None => folder.is_counted.then(|| folder.text.clone()),
            },
        }
    }
}

/// The columns and the size of the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Block {
    pub box_width: i32,
    rows: i32,
    /// What the frame gets more in its width, and its least height.
    pub width: i32,
    pub height: i32,
}

fn wide(text: &str, step: i32) -> i32 {
    let count = i32::try_from(text.chars().count()).unwrap_or(i32::MAX);
    (count.min(100) * step + 9) / 10
}

/// The width that a quiet box with this name and this text needs.
pub(crate) fn quiet_width(name: &str, text: Option<&str>) -> i32 {
    // `part of the Go module` is never cut (D874), and no number of URLs.
    let most = match text {
        Some(text) if text.contains(BESIDE) => MOST_BOTH,
        Some(text) if text.starts_with(PART_OF) => MOST,
        _ => MOST_REASON,
    };
    let text = text.map_or(0, |text| wide(text, REASON));
    (wide(name, NAME) + SIDES)
        .max((text + SIDES).min(most))
        .clamp(LEAST, most.max(MOST))
}

/// The scale of a picture of this size in the stage of 20b.
pub(crate) fn fit((width, height): (f64, f64)) -> f64 {
    (STAGE_WIDTH / width)
        .min(STAGE_HEIGHT / height)
        .min(LARGEST_FIT)
}

impl Block {
    /// The block of `count` boxes with the columns that show the picture
    /// largest in the stage of 20b; then the one that makes the frame the
    /// least higher; then the fewest columns. `size` gives the size of the
    /// picture for a frame that is so much wider and at least so high.
    pub(crate) fn best(
        count: usize,
        box_width: i32,
        frame: f64,
        size: impl Fn(i32, i32) -> (f64, f64),
    ) -> Block {
        let count = i32::try_from(count).unwrap_or(1000).max(1);
        let mut best: Option<(f64, f64, Block)> = None;
        for columns in 1..=count {
            let rows = (count + columns - 1) / columns;
            let block = Block {
                box_width,
                rows,
                width: columns * (box_width + GAP) - GAP + PAD,
                height: TOP + rows * QUIET_STEP - (QUIET_STEP - QUIET_HEIGHT) + PAD,
            };
            let fit = fit(size(block.width, block.height));
            let more = (f64::from(block.height) - frame).max(0.0);
            let is_better = best
                .as_ref()
                .is_none_or(|(old, old_more, _)| fit > *old || (fit >= *old && more < *old_more));
            if is_better {
                best = Some((fit, more, block));
            }
        }
        // `count` is at least 1, so there is always a best one.
        best.map_or(
            Block {
                box_width,
                rows: 1,
                width: 0,
                height: 0,
            },
            |(_, _, block)| block,
        )
    }

    /// The place of a box from the left and from the top of the block, whose
    /// top is the top of the frame.
    pub(crate) fn at(&self, number: usize) -> (i32, i32) {
        let number = i32::try_from(number).unwrap_or(0);
        (
            number / self.rows * (self.box_width + GAP),
            TOP + number % self.rows * QUIET_STEP,
        )
    }
}

/// The places with the block at the right in the frame. `make` gives the
/// places of the picture with a frame of at least a height.
pub(super) fn with_block(picture: &LevelPicture, make: impl Fn(f64) -> LevelPlaces) -> LevelPlaces {
    let mut placed = make(0.0);
    let (Some(frame), false) = (placed.frame, picture.quiet.is_empty()) else {
        return placed;
    };
    let widths = picture
        .quiet
        .iter()
        .map(|folder: &TopFolder| quiet_width(&folder.name, Some(&folder.text)));
    // The size of a picture is far below 2⁵³.
    #[allow(clippy::cast_precision_loss)]
    let (width, height) = (placed.width as f64, placed.height as f64);
    let right = frame.x.value() + frame.width.value();
    let old = frame.height_now.value();
    let block = Block::best(
        picture.quiet.len(),
        widths.max().unwrap_or(LEAST),
        old,
        |more, least| {
            (
                width.max(right + f64::from(more) + MARGIN),
                height + (f64::from(least) - old).max(0.0),
            )
        },
    );
    if f64::from(block.height) > old {
        placed = make(f64::from(block.height));
    }
    add(&mut placed, picture, &block);
    if let Some(now) = placed.now.as_deref_mut() {
        add(now, picture, &block);
    }
    placed
}

fn add(placed: &mut LevelPlaces, picture: &LevelPicture, block: &Block) {
    let Some(frame) = &mut placed.frame else {
        return;
    };
    let right = frame.x.value() + frame.width.value();
    let width = Decimal::of(f64::from(block.box_width));
    placed.quiet = Some(QuietPlaces {
        width,
        boxes: picture
            .quiet
            .iter()
            .enumerate()
            .map(|(number, folder)| {
                let (x, y) = block.at(number);
                let (x, y) = (right + f64::from(x), frame.y.value() + f64::from(y));
                QuietPlace::new(folder, Decimal::of(x), Decimal::of(y), width)
            })
            .collect(),
    });
    *frame = FramePlace {
        width: Decimal::of(frame.width.value() + f64::from(block.width)),
        ..*frame
    };
    let needed = super::number::round_up(right + f64::from(block.width) + MARGIN);
    placed.width = placed.width.max(needed);
}
