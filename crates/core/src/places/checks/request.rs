//! The rules of the picture of a request that the tests check (33b, "The
//! tests"): each part is in the frame of its folder and in no other, no
//! line crosses a box or a row, and no word is on a line, a box or a word.

use super::super::{BoxPlace, LevelPlaces, LinePlace, QUIET_HEIGHT, WordPlace};
use super::{Rect, groups, near};
use crate::levels::Band;
use crate::request::Look;

/// Points of a path with its corners as they were before they got round.
fn corners(path: &str) -> Vec<(f64, f64)> {
    let mut points = Vec::new();
    let mut rest = path;
    while let Some(sign) = rest.chars().next() {
        let end = rest[1..].find(['L', 'Q']).map_or(rest.len(), |at| at + 1);
        let numbers: Vec<f64> = rest[1..end]
            .split(' ')
            .filter_map(|number| number.parse().ok())
            .collect();
        match (sign, numbers.as_slice()) {
            ('M' | 'L', [x, y]) | ('Q', [x, y, _, _]) => points.push((*x, *y)),
            _ => return Vec::new(),
        }
        rest = &rest[end..];
    }
    points
}

/// One line that several boxes share, by its straight pieces.
type Pieces = Vec<((f64, f64), (f64, f64))>;

/// The shared lines (33c), each with its pieces up to its arrow heads.
fn shared(placed: &LevelPlaces) -> Vec<(&str, Pieces)> {
    let lines = placed.flow.iter().flat_map(|flow| &flow.shared);
    lines
        .map(|line| (line.path.as_str(), pieces(&line.path)))
        .collect()
}

fn pieces(path: &str) -> Pieces {
    let mut pieces = Vec::new();
    let mut at = (0.0, 0.0);
    let mut rest = path;
    while let Some(sign) = rest.chars().next() {
        let end = rest[1..]
            .find(['M', 'L', 'Q', 'H', 'V'])
            .map_or(rest.len(), |at| at + 1);
        let numbers: Vec<f64> = rest[1..end]
            .split(' ')
            .filter_map(|number| number.parse().ok())
            .collect();
        let next = match (sign, numbers.as_slice()) {
            ('M', [x, y]) => {
                at = (*x, *y);
                at
            }
            ('H', [x]) => (*x, at.1),
            ('V', [y]) => (at.0, *y),
            (_, [.., x, y]) => (*x, *y),
            _ => at,
        };
        if next != at {
            pieces.push((at, next));
        }
        at = next;
        rest = &rest[end..];
    }
    pieces
}

/// The area that a straight line has, a little inside its ends.
fn crosses(a: (f64, f64), b: (f64, f64), rect: Rect) -> bool {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    x0 < rect.right() && x1 > rect.x && y0 < rect.bottom() && y1 > rect.y
}

fn word(place: &WordPlace) -> Rect {
    // At most 200 characters: exact as a floating-point number.
    #[allow(clippy::cast_precision_loss)]
    let count = place.text.chars().count().min(200) as f64;
    Rect {
        x: place.x.value(),
        y: place.y.value() - 10.0,
        width: count * 7.0,
        height: 12.0,
    }
}

pub(super) fn inside(rect: Rect, frame: Rect) -> bool {
    rect.x >= frame.x
        && rect.right() <= frame.right()
        && rect.y >= frame.y
        && rect.bottom() <= frame.bottom()
}

/// The quiet boxes of the top folders (33a, D759).
pub(super) fn quiet(placed: &LevelPlaces) -> Vec<(String, Rect)> {
    let Some(quiet) = &placed.quiet else {
        return Vec::new();
    };
    let boxes = quiet.boxes.iter().map(|place| {
        let rect = Rect {
            x: place.x.value(),
            y: place.y.value(),
            width: quiet.width.value(),
            height: f64::from(QUIET_HEIGHT),
        };
        (format!("(folder {})", place.path), rect)
    });
    boxes.collect()
}

/// Each break of the rules, as a text.
pub(super) fn problems(placed: &LevelPlaces) -> Vec<String> {
    let mut problems = folders(placed);
    let mut solid: Vec<(String, Rect)> = placed
        .boxes
        .iter()
        .filter(|item| item.look != Some(Look::Frame))
        .map(|item| (item.part.to_string(), Rect::of(item)))
        .collect();
    solid.extend(placed.rows.iter().map(|row| {
        let rect = Rect {
            x: row.x.value(),
            y: row.y.value(),
            width: row.width.value(),
            height: 24.0,
        };
        (format!("(row {})", row.text), rect)
    }));
    solid.extend(quiet(placed));
    for (at, (name, rect)) in solid.iter().enumerate() {
        for (other, other_rect) in &solid[at + 1..] {
            if rect.overlaps(*other_rect) {
                problems.push(format!("the box {name} overlaps the box {other}"));
            }
        }
    }
    let mut routes: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    // The places of now keep a removed line only for its position.
    let lines = || {
        let gone = |part| !placed.boxes.iter().any(|item| &item.part == part);
        let lines = placed.lines.iter();
        lines.filter(move |line| !(line.removed && (gone(&line.from) || gone(&line.to))))
    };
    for line in lines() {
        let name = format!("the line {} -> {}", line.from, line.to);
        let mut points = corners(&line.path);
        // Not to a box that `+N more` hides, or to a file with no box (33i).
        if line.path.is_empty() && line.quiet {
            let has_box = |part| placed.boxes.iter().any(|item| &item.part == part);
            // The first picture has lines that are only on the cards (33j).
            if placed.open.is_none() || !(has_box(&line.from) && has_box(&line.to)) {
                continue;
            }
        }
        if points.len() < 2 {
            problems.push(format!("{name} has no route"));
            continue;
        }
        points.pop();
        points.push((line.arrow.x.value(), line.arrow.y.value()));
        problems.extend(ends(placed, line, &points, &name));
        for pair in points.windows(2) {
            if let Some((other, _)) = solid.iter().find(|(_, r)| crosses(pair[0], pair[1], *r)) {
                problems.push(format!("{name} goes through the box {other}"));
            }
        }
        for pair in points.windows(2) {
            if let Some(frame) =
                frames(placed).find(|(_, rect)| is_on_border(pair[0], pair[1], *rect))
            {
                problems.push(format!("{name} runs on the border of {}", frame.0));
            }
        }
        // A quiet line shows only with its box, above the words.
        if !(line.quiet && placed.flow.is_some()) {
            routes.push((name, points));
        }
    }
    for (number, shared) in shared(placed).iter().enumerate() {
        let name = format!("the shared line {number}");
        for (a, b) in &shared.1 {
            if let Some((other, _)) = solid.iter().find(|(_, r)| crosses(*a, *b, *r)) {
                problems.push(format!("{name} goes through the box {other}"));
            }
            routes.push((name.clone(), vec![*a, *b]));
        }
    }
    let first = placed.request.iter();
    let requests: Vec<_> = first
        .flat_map(|request| std::iter::once(request).chain(&request.others))
        .collect();
    for request in &requests {
        let points = corners(&request.path);
        for pair in points.windows(2) {
            if let Some((other, _)) = solid.iter().find(|(_, r)| crosses(pair[0], pair[1], *r)) {
                problems.push(format!(
                    "a line of the request goes through the box {other}"
                ));
            }
        }
        routes.push(("a line of the request".to_owned(), points));
    }
    let mut words: Vec<(&str, Rect)> = Vec::new();
    let places = lines().filter_map(|line| line.word.as_ref());
    let places = places.chain(requests.iter().map(|request| &request.word));
    let flow = placed.flow.iter();
    let own = flow.flat_map(|flow| {
        flow.shared
            .iter()
            .map(|line| &line.word)
            .chain(&flow.captions)
    });
    for place in places.chain(own) {
        let rect = word(place);
        let text = place.text.as_str();
        for (name, points) in &routes {
            if points.windows(2).any(|p| crosses(p[0], p[1], rect)) {
                problems.push(format!("the word {text} is on {name}"));
            }
        }
        for (name, other) in &solid {
            if rect.overlaps(*other) {
                problems.push(format!("the word {text} is on the box {name}"));
            }
        }
        for (other, other_rect) in &words {
            if rect.overlaps(*other_rect) {
                problems.push(format!("the word {text} is on the word {other}"));
            }
        }
        words.push((text, rect));
    }
    problems
}

/// The open folders and the frame of the App, with their names.
fn frames(placed: &LevelPlaces) -> impl Iterator<Item = (&str, Rect)> {
    let app = placed.frame.map(|frame| Rect {
        x: frame.x.value(),
        y: frame.y.value(),
        width: frame.width.value(),
        height: frame.height.value(),
    });
    placed
        .boxes
        .iter()
        .filter(|item| item.look == Some(Look::Frame))
        .map(|item| (item.part.as_str(), Rect::of(item)))
        .chain(app.map(|rect| ("the App", rect)))
}

/// True when a part of the line is the border of the frame for the eye.
fn is_on_border(a: (f64, f64), b: (f64, f64), frame: Rect) -> bool {
    let long = |a: f64, b: f64, from: f64, to: f64| a.max(b).min(to) - a.min(b).max(from) > 12.0;
    let x_side = near(a.0, b.0)
        && [frame.x, frame.right()]
            .iter()
            .any(|x| (a.0 - x).abs() < 4.0);
    let y_side = near(a.1, b.1)
        && [frame.y, frame.bottom()]
            .iter()
            .any(|y| (a.1 - y).abs() < 4.0);
    (x_side && long(a.1, b.1, frame.y, frame.bottom()))
        || (y_side && long(a.0, b.0, frame.x, frame.right()))
}

/// The frame of the open part.
fn frame_of(placed: &LevelPlaces) -> Option<Rect> {
    placed.frame.map(|frame| Rect {
        x: frame.x.value(),
        y: frame.y.value(),
        width: frame.width.value(),
        height: frame.height.value(),
    })
}

/// Rule 1 of 33a: a part with a path is in the frame of its folder, and in
/// each frame above it, and in no other frame.
fn folders(placed: &LevelPlaces) -> Vec<String> {
    let mut problems = Vec::new();
    let items: Vec<&BoxPlace> = placed.boxes.iter().collect();
    let app = frame_of(placed);
    for item in &items {
        let rect = Rect::of(item);
        // A row at a side of an open folder (33i).
        let is_beside = matches!(item.band, Band::UsesLevel | Band::UsedByLevel);
        if let Some(app) = app
            && inside(rect, app) != (item.look.is_some() && !is_beside)
        {
            problems.push(format!("the box {} is not in its App", item.part));
        }
        for frame in items.iter().filter(|other| other.look == Some(Look::Frame)) {
            if frame.part == item.part || item.look.is_none() {
                continue;
            }
            let is_module = |name: &ikarita_model::StableName| name.as_str().starts_with("module:");
            let between = if is_module(&frame.part) { "::" } else { "/" };
            let below = format!("{}{between}", frame.part.key());
            // The name of a crate has no path, and the one of the own file of
            // a module has the path of the file.
            let has_path = is_module(&frame.part) == is_module(&item.part)
                && !item.part.as_str().starts_with("crate:");
            // The name of a part of `src/` (33c) or of a crate (33j) has no
            // path: the examples compare its file with the frame.
            let belongs = if placed.flow.is_some() || placed.open.is_none() || !has_path {
                inside(rect, Rect::of(frame))
            } else {
                item.part.key().starts_with(&below)
            };
            if belongs != inside(rect, Rect::of(frame)) {
                problems.push(format!(
                    "the box {} is not in the frame of its folder: {}",
                    item.part, frame.part
                ));
            }
            if !belongs && rect.overlaps(Rect::of(frame)) && !inside(Rect::of(frame), rect) {
                problems.push(format!("the box {} is on {}", item.part, frame.part));
            }
        }
    }
    problems.extend(groups::problems(placed));
    problems
}

fn ends(placed: &LevelPlaces, line: &LinePlace, points: &[(f64, f64)], name: &str) -> Vec<String> {
    let is_on = |rect: Rect, (x, y): (f64, f64)| {
        let x_side = near(x, rect.x) || near(x, rect.right());
        let y_side = near(y, rect.y) || near(y, rect.bottom());
        (x_side && y > rect.y && y < rect.bottom()) || (y_side && x > rect.x && x < rect.right())
    };
    // The box of the App itself is its frame (D1085).
    let frame = frame_of(placed);
    let on_side = |part: &ikarita_model::StableName, at: (f64, f64)| {
        let is_app = Some(part) == placed.open.as_ref();
        let boxes = placed.boxes.iter().filter(|b| &b.part == part);
        let rects = boxes
            .map(Rect::of)
            .chain(frame.into_iter().filter(|_| is_app));
        rects.into_iter().any(|rect| is_on(rect, at))
    };
    // A joined line ends at a quiet frame (33j).
    let last = points[points.len() - 1];
    let mut groups = placed.groups.iter().map(groups::rect);
    let to_group = groups.any(|rect| is_on(rect, last));
    let mut problems = Vec::new();
    if !on_side(&line.from, points[0]) || !(to_group || on_side(&line.to, last)) {
        problems.push(format!("{name} does not start and end on its boxes"));
    }
    problems
}
