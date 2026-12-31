//! The place of the word of each line (33b, "The lines"): beside its line,
//! on no box, no other line and no other word.

use super::shapes::{GRID, Rect, text_width};

/// The size of a word: tenths of a point for each character, and its
/// height.
const CHAR: i32 = 74;
pub(super) const HEIGHT: i32 = 16;
const SPACE: i32 = 5;

/// What a word must not touch: the boxes, the heads and the rows; the
/// routes of the other lines; and, when it can, the borders of the frames.
pub(super) struct Taken<'a> {
    pub rects: &'a [Rect],
    pub routes: &'a [Vec<(i32, i32)>],
    pub frames: &'a [Rect],
    /// True when no word stands beside a box that its line does not reach, or
    /// on a border: the line has no word then.
    pub no_heads: bool,
    /// A word outside the picture would be cut.
    pub width: i32,
}

impl Taken<'_> {
    /// No other line is so near that a person can read the word for it.
    fn is_alone(&self, rect: &Rect, own: &[(i32, i32)], away: i32) -> bool {
        let wide = Rect {
            x: rect.x - away,
            y: rect.y - away,
            width: rect.width + 2 * away,
            height: rect.height + 2 * away,
        };
        let others = self.routes.iter().filter(|route| route.as_slice() != own);
        !others
            .flat_map(|route| route.windows(2))
            .any(|pair| wide.is_crossed(pair[0], pair[1]))
    }

    /// The word does not touch the top or the bottom of a box that its line
    /// does not reach.
    fn is_no_head(&self, rect: &Rect, own: &[(i32, i32)]) -> bool {
        let ends = [own.first(), own.last()];
        !self.no_heads
            || !self.rects.iter().any(|other| {
                let space = (other.y - rect.bottom()).max(rect.y - other.bottom());
                let is_over = rect.x < other.right() && other.x < rect.right();
                let is_end = ends.iter().flatten().any(|end| {
                    (other.x - GRID..=other.right() + GRID).contains(&end.0)
                        && (other.y - GRID..=other.bottom() + GRID).contains(&end.1)
                });
                is_over && (0..GRID).contains(&space) && !is_end
            })
    }

    fn is_free(&self, rect: &Rect, borders: bool) -> bool {
        let crossed = |route: &Vec<(i32, i32)>| {
            route
                .windows(2)
                .any(|pair| rect.is_crossed(pair[0], pair[1]))
        };
        // Not close to a border either.
        let wide = Rect {
            x: rect.x - SPACE,
            width: rect.width + 2 * SPACE,
            ..*rect
        };
        let on_border = |frame: &Rect| {
            let (x0, x1) = (frame.x, frame.right());
            let (y0, y1) = (frame.y, frame.bottom());
            [
                ((x0, y0), (x1, y0)),
                ((x0, y1), (x1, y1)),
                ((x0, y0), (x0, y1)),
                ((x1, y0), (x1, y1)),
            ]
            .iter()
            .any(|(a, b)| wide.is_crossed(*a, *b))
        };
        rect.x >= 0
            && rect.right() <= self.width
            && !self.rects.iter().any(|other| rect.meets(other))
            && !self.routes.iter().any(crossed)
            && !(borders && self.frames.iter().any(on_border))
    }
}

/// The rectangle of the word of a route; `None` when no place is free.
pub(super) fn place(word: &str, route: &[(i32, i32)], taken: &Taken) -> Option<Rect> {
    let width = text_width(word, CHAR);
    let mut segments: Vec<((i32, i32), (i32, i32))> =
        route.windows(2).map(|pair| (pair[0], pair[1])).collect();
    // The longest segment first; a stable sort keeps the order of the route.
    segments.sort_by_key(|(a, b)| std::cmp::Reverse((a.0 - b.0).abs() + (a.1 - b.1).abs()));
    let tries = [(true, 2 * GRID), (true, GRID), (true, 0), (false, 0)];
    // Such a word is not on the border of a frame either.
    let tries = &tries[..if taken.no_heads { 3 } else { 4 }];
    for &(borders, alone) in tries {
        for &(a, b) in &segments {
            let middle = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            let half = ((a.0 - b.0).abs() + (a.1 - b.1).abs()) / 2;
            let mut away = 0;
            while away <= half {
                for shift in [-away, away] {
                    let sides = if a.1 == b.1 {
                        let x = middle.0 + shift - width / 2;
                        [(x, a.1 - HEIGHT - SPACE), (x, a.1 + SPACE)]
                    } else {
                        let y = middle.1 + shift - HEIGHT / 2;
                        [(a.0 + SPACE + 3, y), (a.0 - SPACE - 3 - width, y)]
                    };
                    for (x, y) in sides {
                        let rect = Rect {
                            x,
                            y,
                            width,
                            height: HEIGHT,
                        };
                        if taken.is_free(&rect, borders)
                            && taken.is_alone(&rect, route, alone)
                            && taken.is_no_head(&rect, route)
                        {
                            return Some(rect);
                        }
                    }
                }
                away += GRID / 2;
            }
        }
    }
    None
}
