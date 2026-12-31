//! The height of the two sides of an open folder of a crate (33i): many
//! folders beside it do not make the folder too small to read.

use super::Inside;
use super::files::Files;
use super::layout::{Column, high_of, wide_of};
use super::outside::{Around, files_use_it};
use crate::request::changed::More;
use crate::request::{Item, Look};

/// The size that the folders at the right can make the picture, in percent.
/// With the row of the path above it, the picture is then at 65.
const LEAST: i32 = 72;

impl Files<'_> {
    /// Closes the folders at the right from the last one, and all the ones at
    /// the left, when a column makes the picture smaller than the rest of it
    /// needs.
    pub(super) fn fit(&self, around: &mut Around, items: &[Item]) {
        if !self.is_crate {
            return;
        }
        let own = Column::height(items);
        let free = high_of(wide_of(&around.left, items, &around.right));
        let most = own.max(free).max(high_of(118_000 / LEAST));
        for at in (1..around.right.len()).rev() {
            if Column::height(&around.right) <= most {
                break;
            }
            close(&mut around.right[at]);
        }
        let most = own.max(free).max(Column::height(&around.right));
        if Column::height(&around.left) <= most {
            return;
        }
        // Who asks the most is the first one, below the way of a request.
        let left = std::mem::take(&mut around.left);
        let mut rows: Vec<_> = left.into_iter().zip(&around.callers).collect();
        rows.sort_by_key(|(_, (first, files))| (!first, std::cmp::Reverse(*files)));
        for (mut item, (_, files)) in rows {
            if close(&mut item) {
                item.text = Some(files_use_it(*files));
            }
            around.left.push(item);
        }
    }
}

/// How far the column at the left starts below the first row of the folder: a
/// request that comes in at this row passes above who uses it.
pub(super) fn low(items: &[Item], inside: &Inside) -> i32 {
    let comes_in = |item: Option<&Item>| item.is_some_and(|item| item.declares);
    let is_free = !inside.is_crate || comes_in(inside.left.first());
    if is_free || !comes_in(items.first()) {
        return 0;
    }
    Column::height(&items[..1])
}

/// One row for a folder that shows its files. True when it was open.
fn close(item: &mut Item) -> bool {
    let is_open = item.look == Look::Frame;
    if is_open {
        item.look = Look::Small;
        item.items.clear();
        item.more = More::default();
    }
    is_open
}
