//! The lines of the request to the boxes beside the way in whose files
//! declare URLs too, for example the plugins of an App (33a, D1074).

use std::collections::BTreeMap;

use ikarita_model::StableName;

use super::drawing::{Drawing, request_word};
use super::router::{End, Router};
use super::shapes::{GRID, Rect};

/// One line of the request.
pub(super) struct Arrival {
    /// The box at its end, when it is not the way in.
    pub part: Option<StableName>,
    pub route: Vec<(i32, i32)>,
    /// The place of its word.
    pub word: Rect,
}

impl Drawing<'_> {
    /// One line from the left into each of these boxes. The word of each one
    /// is on no other word.
    pub(super) fn other_requests(
        &self,
        router: &mut Router,
        ends: &BTreeMap<&StableName, End>,
        taken: &[Rect],
    ) -> Vec<Arrival> {
        let mut found: Vec<Arrival> = Vec::new();
        let boxes = self.layout.boxes.iter();
        let boxes = boxes.filter(|placed| placed.item.declares);
        for placed in boxes {
            let middle = placed.rect.y + placed.rect.height / 2;
            let is_free = |y: &i32| {
                let word = request_word(*y);
                !taken.iter().any(|other| word.meets(other))
                    && !found.iter().any(|other| word.meets(&other.word))
            };
            let mut heights = (0..).map(|step| middle + step * GRID).take(LANES);
            let Some(y) = heights.find(is_free) else {
                continue;
            };
            let start = End {
                rect: Rect {
                    x: 0,
                    y: y - GRID,
                    width: GRID,
                    height: 2 * GRID,
                },
                number: usize::MAX,
                frame: false,
            };
            // No line passes over the word, and not its own one.
            router.block(&request_word(y));
            let end = ends.get(&placed.item.part);
            if let Some(route) = end.and_then(|end| router.route(&start, end)) {
                found.push(Arrival {
                    part: Some(placed.item.part.clone()),
                    route,
                    word: request_word(y),
                });
            }
        }
        found
    }
}

/// How many heights a line can start at, to keep its word free.
const LANES: usize = 24;
