//! One picture of a request in the work: the boxes with their places, the
//! routes of the lines around them, and the places of the words.

use std::collections::BTreeMap;

use ikarita_model::{StableName, Station};

use super::arrivals::Arrival;
use super::layout::Layout;
use super::outside::{self, LEFT, TOP};
use super::router::{End, Router};
use super::shapes::{GRID, Rect, text_width};
use super::words::{self, Taken};
use super::work::{self, Below};
use super::{Item, Look, Request, inside};
use crate::levels::{Band, LevelPicture, PictureBox};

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

    /// The boxes in no frame, and for each one the middles of the boxes at
    /// the other ends of its lines.
    fn ends_of(
        picture: &'a LevelPicture,
        request: &Request,
        layout: &Layout,
        all: bool,
    ) -> (Vec<&'a PictureBox>, BTreeMap<&'a StableName, Vec<i32>>) {
        let known = |name: &StableName| {
            let mut boxes = layout.boxes.iter();
            boxes.find(|placed| &placed.item.part == name)
        };
        let mut middles: BTreeMap<&StableName, Vec<i32>> = BTreeMap::new();
        for (line, look) in picture.lines.iter().zip(&request.lines) {
            if look.quiet || (line.removed && !all) {
                continue;
            }
            for (end, other) in [(&line.from, &line.to), (&line.to, &line.from)] {
                if let (None, Some(other)) = (known(end), known(other)) {
                    let middle = other.rect.x + other.rect.width / 2;
                    middles.entry(end).or_default().push(middle);
                }
            }
        }
        let boxes: Vec<&PictureBox> = picture
            .boxes
            .iter()
            .filter(|item| (all || !item.removed) && known(&item.part).is_none())
            .filter(|item| item.band != Band::Code)
            .collect();
        (boxes, middles)
    }

    /// Each box that a line can start or end at.
    fn ends(&self) -> BTreeMap<&StableName, End> {
        let rows = self.rows();
        let inside = self.layout.boxes.iter().map(|placed| {
            let is_row = rows.contains(&&placed.item.part);
            (
                &placed.item.part,
                if is_row {
                    work::on_lines(&placed.rect)
                } else {
                    placed.rect
                },
                placed.item.look == Look::Frame,
            )
        });
        let outside = self
            .outside
            .iter()
            .map(|(item, rect)| (&item.part, *rect, false));
        // The App itself, for a box that no part of it uses (D1085).
        let app = self.picture.open.iter();
        let app = app.map(|app| (app, self.layout.frame, true));
        inside
            .chain(outside)
            .chain(app)
            .enumerate()
            .map(|(number, (name, rect, frame))| {
                (
                    name,
                    End {
                        rect,
                        number,
                        frame,
                    },
                )
            })
            .collect()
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
        if self.request.inside.is_some() {
            router.direct = true;
            // No line passes the boxes of the path.
            router.block(&Rect {
                x: 0,
                y: 0,
                width,
                height: outside::TOP - 2 * GRID,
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
        let is_back = |from: &StableName, to: &StableName| {
            whole.is_some_and(|whole| {
                let from = ends.get(from).filter(|from| !from.frame);
                *to == whole.item.part && from.is_some_and(|from| from.rect.x > whole.rect.x)
            })
        };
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
                    .zip(ends.get(&line.to))
                    .and_then(|(from, to)| router.route(from, to))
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
