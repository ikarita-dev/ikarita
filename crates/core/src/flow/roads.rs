//! The way of each line of a flow: through the lanes beside the columns, so
//! that no line passes a box. Several lines of one lane lie on each other.

use ikarita_model::StableName;

use super::FlowPicture;
use super::folder_box;
use super::layout::{Layout, Placed};
use crate::request::Rect;

pub(super) type Road = Vec<(i32, i32)>;

/// Where a line can start or end.
enum Spot<'l, 'a> {
    Box(&'l Placed<'a>),
    Source,
    Pages(Rect),
    Browser(Rect),
    Below(Rect, usize),
}

/// The y where a line comes into a box, and where one leaves it.
pub(super) fn into(own: &Placed) -> i32 {
    own.rect.y
        + if own.lines.is_some() {
            24
        } else {
            own.rect.height / 2
        }
}

pub(super) fn out(own: &Placed) -> i32 {
    if own.lines.is_some() {
        own.rect.bottom() - 12
    } else {
        own.rect.y + own.rect.height / 2
    }
}

pub(super) struct Roads<'l, 'a> {
    pub layout: &'l Layout<'a>,
    pub flow: &'a FlowPicture,
}

impl<'l, 'a> Roads<'l, 'a> {
    fn spot(&self, name: &StableName) -> Option<Spot<'l, 'a>> {
        let layout = self.layout;
        if let Some(own) = layout.boxes.iter().find(|own| own.item.part == *name) {
            return Some(Spot::Box(own));
        }
        if let Some((_, rect, row)) = layout.outside.iter().find(|(item, ..)| item.part == *name) {
            return Some(Spot::Below(*rect, *row));
        }
        let mut browsers = self.flow.browsers.iter().zip(&layout.browsers);
        if let Some((_, rect)) = browsers.find(|(own, _)| own.part == *name) {
            return Some(Spot::Browser(*rect));
        }
        if self
            .flow
            .pages
            .as_ref()
            .is_some_and(|pages| folder_box(&pages.path) == *name)
        {
            return layout.pages.map(Spot::Pages);
        }
        (folder_box(&self.flow.source) == *name).then_some(Spot::Source)
    }

    /// The road of one line. `number` keeps the lines to the boxes below
    /// apart; `drops` is true for a line that shows at rest.
    pub(super) fn road(
        &self,
        from: &StableName,
        to: &StableName,
        number: i32,
        drops: bool,
    ) -> Road {
        let Some((from, to)) = self.spot(from).zip(self.spot(to)) else {
            return Road::new();
        };
        let layout = self.layout;
        let source = layout.source;
        match (from, to) {
            (Spot::Box(a), Spot::Box(b)) => self.between(a, b),
            (Spot::Source, Spot::Pages(rect)) => {
                vec![(source.right(), source.y + 18), (rect.x, source.y + 18)]
            }
            (Spot::Source, Spot::Browser(rect)) => {
                vec![(source.right(), rect.y + 24), (rect.x, rect.y + 24)]
            }
            (Spot::Pages(pages), Spot::Browser(rect)) => {
                let x = rect.x + rect.width / 2;
                vec![(x, pages.bottom()), (x, rect.y)]
            }
            (Spot::Box(a), Spot::Pages(rect)) => self.across(a, rect, source.y + 18),
            (Spot::Box(a), Spot::Browser(rect)) => self.across(a, rect, rect.y + 24),
            (Spot::Source, Spot::Below(rect, row)) => self.under(&rect, row, number),
            (Spot::Below(rect, row), Spot::Source) => reversed(self.under(&rect, row, number)),
            (Spot::Box(a), Spot::Below(rect, row)) => self.down(a, &rect, row, number, drops),
            (Spot::Below(rect, row), Spot::Box(a)) => {
                reversed(self.down(a, &rect, row, number, false))
            }
            (Spot::Below(a, up), Spot::Below(b, down)) => self.below(&a, up, &b, down),
            _ => Road::new(),
        }
    }

    /// From the right side of a box to its lane at `x`: from a helper at the
    /// left, over the one beside it.
    fn side(a: &Placed, y: i32, x: i32) -> Road {
        let right = a.rect.right();
        match a.beside {
            None => vec![(right, y), (x, y)],
            Some(gap) => vec![(right, y), (gap, y), (gap, a.rect.y - 4), (x, a.rect.y - 4)],
        }
    }

    /// The free lane at the bottom of `src/`.
    fn channel(&self) -> i32 {
        self.layout.source.bottom() - 6
    }

    fn between(&self, a: &Placed, b: &Placed) -> Road {
        let lane = |column: usize| self.layout.columns[column].lane;
        let (y, end) = (out(a), into(b));
        if a.column < b.column {
            let mut road = Self::side(a, y, lane(a.column));
            if lane(b.column - 1) != lane(a.column) {
                road.push((lane(a.column), self.channel()));
                road.push((lane(b.column - 1), self.channel()));
            }
            road.extend([(lane(b.column - 1), end), (b.rect.x, end)]);
            return road;
        }
        if a.column == b.column {
            let x = lane(a.column);
            return [Self::side(a, y, x), reversed(Self::side(b, end, x))].concat();
        }
        let mut road = vec![(a.rect.x, y), (lane(a.column - 1), y)];
        if lane(b.column) != lane(a.column - 1) {
            road.push((lane(a.column - 1), self.channel()));
            road.push((lane(b.column), self.channel()));
        }
        road.extend(reversed(Self::side(b, end, lane(b.column))));
        road
    }

    fn across(&self, a: &Placed, to: Rect, end: i32) -> Road {
        let lane = self.layout.columns[a.column].lane;
        let x = self.layout.source.right() + 30;
        let y = out(a);
        let end = vec![
            (lane, self.channel()),
            (x, self.channel()),
            (x, end),
            (to.x, end),
        ];
        [Self::side(a, y, lane), end].concat()
    }

    /// From the bottom of `src/` to a box below.
    fn under(&self, to: &Rect, row: usize, number: i32) -> Road {
        let source = self.layout.source;
        let x = (to.x + to.width / 2).clamp(source.x + 24, source.right() - 24);
        self.fall(vec![(x, source.bottom())], to, row, number)
    }

    /// Between two boxes below: under the row of the higher one, then to the
    /// other one from there.
    fn below(&self, a: &Rect, up: usize, b: &Rect, down: usize) -> Road {
        if up > down {
            return reversed(self.below(b, down, a, up));
        }
        let boxes = self.layout.outside.iter();
        let row = boxes.filter(|(_, _, own)| *own == up);
        let y = row.map(|(_, rect, _)| rect.bottom()).max().unwrap_or(0) + 12;
        let middle = |rect: &Rect| rect.x + rect.width / 2;
        let start = vec![(middle(a), a.bottom()), (middle(a), y)];
        if up == down {
            return [start, vec![(middle(b), y), (middle(b), b.bottom())]].concat();
        }
        if down == up + 1 {
            return [start, vec![(middle(b), y), (middle(b), b.y)]].concat();
        }
        let gap = b.x - 12;
        let above = b.y - 18;
        let end = vec![(gap, y), (gap, above), (middle(b), above), (middle(b), b.y)];
        [start, end].concat()
    }

    fn down(&self, a: &Placed, to: &Rect, row: usize, number: i32, drops: bool) -> Road {
        if drops && a.is_last {
            let middle = to.x + to.width / 2;
            let x = middle.clamp(a.rect.x + 12, a.rect.right() - 12);
            return self.fall(vec![(x, a.rect.bottom())], to, row, number);
        }
        let lane = self.layout.columns[a.column].lane;
        // Not on the shared line of the lane.
        let x = if drops {
            lane.min(self.layout.columns[a.column].right + 12 + 6 * (number % 3))
        } else {
            lane
        };
        self.fall(Self::side(a, out(a), x), to, row, number)
    }

    /// Down from the last point to the top of a box below: beside the boxes
    /// of the rows above it.
    fn fall(&self, mut road: Road, to: &Rect, row: usize, number: i32) -> Road {
        let x = road.last().map_or(0, |last| last.0);
        let middle = to.x + to.width / 2;
        let turn = self.layout.frame.bottom() + 6 + 4 * (number % 4);
        if row == 0 {
            // Straight down when the box is under the line.
            let end = if x > to.x + 16 && x < to.right() - 16 {
                x
            } else {
                middle
            };
            if end != x {
                road.extend([(x, turn), (end, turn)]);
            }
            road.push((end, to.y));
            return road;
        }
        let mut gaps: Vec<i32> = self
            .layout
            .outside
            .iter()
            .filter(|(_, _, own)| *own < row)
            .map(|(_, rect, _)| rect.right() + 12)
            .collect();
        gaps.sort_by_key(|gap| (gap - middle).abs());
        let is_free = |gap: &i32| {
            let mut above = self.layout.outside.iter().filter(|(_, _, own)| *own < row);
            above.all(|(_, rect, _)| *gap <= rect.x || *gap >= rect.right())
        };
        let gap = gaps.into_iter().find(is_free).unwrap_or(middle);
        road.extend([
            (x, turn),
            (gap, turn),
            (gap, to.y - 18),
            (middle, to.y - 18),
            (middle, to.y),
        ]);
        road
    }
}

fn reversed(mut road: Road) -> Road {
    road.reverse();
    road
}
