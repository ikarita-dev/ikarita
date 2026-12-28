//! The places of the views Structure and Impact in a snapshot (14a, "The
//! levels"): the ones of now, with no room for what only the view Change shows.

use ikarita_core::{Decimal, LevelPlaces};

/// The height of a path box (20b).
const PATH_HEIGHT: i64 = 340;

/// The size of a picture without the room of the boxes that only the view
/// Change shows (D171).
fn size_of_now(placed: &LevelPlaces) -> (u64, u64) {
    let extent = |all: bool| {
        let boxes = placed.boxes.iter().filter(|item| all || !item.change_only);
        let boxes = boxes.map(|item| (item.x, item.y, item.width, item.height));
        let path = placed.path.iter();
        let path = path.map(|item| {
            (
                item.x,
                item.y,
                item.width,
                Decimal::from_tenths(PATH_HEIGHT),
            )
        });
        let frame = placed.frame.iter().map(|own| {
            let height = if all { own.height } else { own.height_now };
            (own.x, own.y, own.width, height)
        });
        let ends = boxes.chain(path).chain(frame);
        ends.fold((0, 0), |(right, bottom), (x, y, width, height)| {
            let (x, y) = (x.tenths() + width.tenths(), y.tenths() + height.tenths());
            (right.max(x), bottom.max(y))
        })
    };
    let (whole, now) = (extent(true), extent(false));
    // The size of the picture is a whole number, so its room goes up.
    let less = |size: u64, whole: i64, now: i64| {
        size.saturating_sub(u64::try_from((whole - now) / 10).unwrap_or(0))
    };
    let width = less(placed.width, whole.0, now.0);
    (width, less(placed.height, whole.1, now.1))
}

/// The places of the views Structure and Impact, when they are not the ones
/// of the view Change (D271).
pub(super) fn of_now(placed: &LevelPlaces) -> Option<LevelPlaces> {
    let mut now = if let Some(now) = placed.now.as_deref() {
        let mut now = now.clone();
        if now.request.is_none() {
            now.width = placed.width;
        }
        now
    } else {
        let is_same = placed.boxes.iter().all(|item| !item.change_only)
            && placed.lines.iter().all(|line| !line.removed);
        if is_same {
            return None;
        }
        placed.clone()
    };
    (now.width, now.height) = size_of_now(&now);
    now.boxes.retain(|item| !item.change_only);
    now.lines.retain(|line| !line.removed);
    if let Some(frame) = &mut now.frame {
        frame.height = frame.height_now;
    }
    now.now = None;
    Some(now)
}
