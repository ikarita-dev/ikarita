//! One picture of a request in the work: the boxes with their places, the
//! routes of the lines around them, and the places of the words.

use std::collections::BTreeMap;

use ikarita_model::{StableName, Station};

use super::arrivals::Arrival;
use super::layout::{Layout, Placed};
use super::outside::{self, LEFT, TOP};
use super::router::Router;
use super::shapes::{GRID, Rect, text_width};
use super::words::{self, Taken};
use super::work::{self, Below};
use super::{Item, Look, Request, inside, repository};
use crate::levels::{LevelPicture, PictureBox};

mod ends;
mod room;

/// The height of the head of a frame that no line passes.
const HEAD: i32 = 36;

/// One drawing in the work: the boxes with their places, and what each
/// line must not touch.
pub(super) struct Drawing<'a> {
    pub picture: &'a LevelPicture,
    pub request: &'a Request,
    pub layout: Layout<'a>,
    pub outside: Vec<(&'a PictureBox, Rect)>,
    all: bool,
}

/// The routes of a drawing and the places of its words.
pub(super) struct Routed {
    /// For each line of the drawing: its position in the picture, and the
    /// points of its route.
    pub routes: Vec<(usize, Vec<(i32, i32)>)>,
    pub words: BTreeMap<usize, Rect>,
    /// The lines of the request with their words: to the way in, then to each
    /// other box whose files declare URLs.
    pub requests: Vec<Arrival>,
}

impl<'a> Drawing<'a> {
    pub(super) fn new(
        picture: &'a LevelPicture,
        request: &'a Request,
        items: &'a [Item],
        all: bool,
    ) -> Self {
        if let (Some(open), Some(inside)) = (&picture.open, &request.inside) {
            let layout = inside::layout(open, items, request, inside, picture);
            return Drawing::around(picture, request, layout, all);
        }
        if let Some(own) = &request.repository {
            let mut layout = repository::layout(items, request, picture);
            let (boxes, middles) = Drawing::ends_of(picture, request, &layout, all);
            let services = own.services.as_ref();
            let is_row = |item: &&PictureBox| services.is_some_and(|own| own.has(&item.part));
            let (rows, boxes): (Vec<_>, Vec<_>) = boxes.into_iter().partition(is_row);
            let place =
                |frame: &Rect| outside::place(picture, &boxes, &middles, frame, &request.notes);
            let outside = repository::outside_boxes(&layout, services, &rows, place);
            layout
                .groups
                .extend(services.and_then(|own| own.group(&outside)));
            return Drawing {
                picture,
                request,
                layout,
                outside,
                all,
            };
        }
        let empty = picture.open.as_ref();
        let mut layout = match empty {
            Some(app) => Layout::new(app, items, request.more, LEFT, TOP),
            None => Layout::default(),
        };
        let lines = picture.lines.iter().map(|line| (&line.from, &line.to));
        let lines: Vec<_> = lines.collect();
        let below = Below::of(&layout, &lines, &picture.boxes);
        let first = layout.frame;
        layout.quiet(items, &picture.quiet, |width, height| {
            // Two parts are wider with the frame; one row is as before.
            let frame = Rect {
                width: if below.is_some() { width } else { first.width },
                ..first
            };
            let below = work::height(below.as_ref(), &picture.boxes, &frame, &request.notes);
            (
                f64::from(width + outside::SIDES),
                f64::from(height + outside::ABOVE + below),
            )
        });
        let (boxes, middles) = Drawing::ends_of(picture, request, &layout, all);
        let (frame, notes) = (&layout.frame, &request.notes);
        let outside = match &below {
            Some(below) => below.place(picture, &boxes, &middles, frame, notes),
            None => outside::place(picture, &boxes, &middles, frame, notes),
        };
        Drawing {
            picture,
            request,
            layout,
            outside,
            all,
        }
    }

    /// The picture of an open folder (33i).
    fn around(
        picture: &'a LevelPicture,
        request: &'a Request,
        layout: Layout<'a>,
        all: bool,
    ) -> Self {
        let (boxes, middles) = Drawing::ends_of(picture, request, &layout, all);
        let outside = inside::outside_boxes(picture, &boxes, &middles, &layout, &request.notes);
        Drawing {
            picture,
            request,
            layout,
            outside,
            all,
        }
    }

    /// The routes of all lines: the ones that show first, then their words,
    /// then the quiet ones, which pass around the words.
    pub(super) fn routes(&self) -> Routed {
        let (width, height) = self.size();
        let mut router = Router::new(width, height);
        let mut taken = self.taken();
        for rect in &taken {
            router.block(rect);
        }
        router.direct = self.request.repository.is_some();
        if self.request.inside.is_some() {
            router.direct = true;
            router.is_long = self.request.items.len() > inside::ROWS;
            // No line passes the boxes of the path.
            router.block(&Rect {
                x: 0,
                y: 0,
                width,
                height: outside::TOP - 2 * GRID,
            });
        }
        if self.request.repository.is_some() {
            // No line passes the head.
            router.block(&Rect {
                x: 0,
                y: 0,
                width,
                height: 3 * GRID,
            });
            // A line passes beside a folder that has none of its ends.
            router.closed = true;
            // Only the ways into the programs are at the left.
            router.avoid(&Rect {
                x: 0,
                y: 0,
                width: outside::LEFT - 2 * GRID,
                height,
            });
        }
        let frames = self.frames();
        for frame in &frames {
            router.frame(frame);
        }
        if let Some(aside) = self.aside() {
            // A line beside a border looks like the border.
            router.avoid(&Rect {
                x: aside.x - GRID,
                y: aside.y - GRID,
                width: aside.width + 2 * GRID,
                height: aside.height + 2 * GRID,
            });
        }
        let mut found = Routed {
            routes: Vec::new(),
            words: BTreeMap::new(),
            requests: self.request_line().into_iter().collect(),
        };
        let mut lines: Vec<Vec<(i32, i32)>> = Vec::new();
        for Arrival { route, word, .. } in &found.requests {
            router.take(route);
            router.block(word);
            taken.push(*word);
            lines.push(route.clone());
        }
        let ends = self.ends();
        for own in self.other_requests(&mut router, &ends, &taken) {
            router.block(&own.word);
            taken.push(own.word);
            lines.push(own.route.clone());
            found.requests.push(own);
        }
        let look = |at: usize| self.request.lines.get(at);
        // The lines back to the folder of the routes are first: between two
        // columns with many lines, their word needs its place.
        let whole = self.layout.boxes.iter().find(|placed| placed.item.whole);
        // The lines to the libraries are first too: a program says beside itself
        // how many it asks (33j).
        let is_first = |to: &StableName| {
            let mut boxes = self.layout.boxes.iter();
            let is_large = |own: &Placed| own.item.look == Look::Large;
            self.request.repository.is_some()
                && boxes.any(|own| own.item.part == *to && !is_large(own))
        };
        let is_back = |from: &StableName, to: &StableName| {
            is_first(to)
                || whole.is_some_and(|whole| {
                    let from = ends.get(from).filter(|from| !from.frame);
                    *to == whole.item.part && from.is_some_and(|from| from.rect.x > whole.rect.x)
                })
        };
        let all_ends = self.picture.lines.iter();
        let on_cards = all_ends.map(|line| (&line.from, &line.to));
        let on_cards = self.request.on_cards(on_cards);
        for (quiet, back) in [(false, true), (false, false), (true, false)] {
            // The line to the answer first, then by the order of the path.
            let mut order: Vec<(usize, usize)> = Vec::new();
            for (at, line) in self.picture.lines.iter().enumerate() {
                let shows = self.all || !line.removed;
                let is_now = quiet || is_back(&line.from, &line.to) == back;
                if shows && is_now && look(at).is_some_and(|look| look.quiet == quiet) {
                    let rank = ends.get(&line.from).map_or(usize::MAX, |end| end.number);
                    order.push((rank, at));
                }
            }
            order.sort_unstable();
            let first = lines.len();
            router.quiet = quiet;
            for &(_, at) in &order {
                let line = &self.picture.lines[at];
                let route = ends
                    .get(&line.from)
                    .zip(self.end_of(at, &line.to, &ends))
                    .filter(|_| !on_cards.contains(&at))
                    .and_then(|(from, to)| router.route(from, &to))
                    .unwrap_or_default();
                let route = self.to_borders(route, &line.from, &line.to);
                lines.push(route.clone());
                found.routes.push((at, route));
            }
            for (position, &(_, at)) in order.iter().enumerate() {
                let Some(word) = look(at).and_then(|look| look.word.as_deref()) else {
                    continue;
                };
                let place = words::place(
                    word,
                    &lines[first + position],
                    &Taken {
                        rects: &taken,
                        routes: &lines,
                        frames: &frames,
                        width,
                    },
                );
                if let Some(rect) = place {
                    router.block(&rect);
                    taken.push(rect);
                    found.words.insert(at, rect);
                }
            }
        }
        found.routes.sort_by_key(|(at, _)| *at);
        found
    }

    /// The line from the left into the way in, with its word outside the
    /// frame of the App.
    fn request_line(&self) -> Option<Arrival> {
        if let Some(inside) = &self.request.inside {
            // To the folder, when no box has a line of its own (33i).
            let mut boxes = self.layout.boxes.iter();
            let is_said = boxes.any(|placed| placed.item.declares);
            let y = self.layout.frame.y + 2 * GRID;
            return (inside.urls > 0 && !is_said).then(|| Arrival {
                part: None,
                route: vec![(GRID, y), (self.layout.frame.x, y)],
                word: request_word(y),
            });
        }
        if self.request.repository.is_some() {
            return None;
        }
        let mut boxes = self.layout.boxes.iter();
        let large = boxes.find(|placed| {
            placed.item.look == Look::Large && placed.item.stations.contains(&Station::WayIn)
        });
        // The folder that is its own routes: the line goes to its head.
        let whole = || self.layout.boxes.iter().find(|placed| placed.item.whole);
        let way_in = large.or_else(whole)?;
        let y = match way_in.item.look {
            Look::Frame => way_in.rect.y + HEAD / 3 * 2,
            _ => way_in.rect.y + way_in.rect.height / 2,
        };
        Some(Arrival {
            part: None,
            route: vec![(GRID, y), (way_in.rect.x, y)],
            word: request_word(y),
        })
    }
}

/// The word on a line of the request that starts at this height.
pub(super) fn request_word(y: i32) -> Rect {
    Rect {
        x: GRID,
        y: y - words::HEIGHT - 5,
        width: text_width("request", 74),
        height: words::HEIGHT,
    }
}
