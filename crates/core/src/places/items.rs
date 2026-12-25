//! The input of the places (08a, "The input"): the boxes sorted by part,
//! the lines sorted by `from`, then `to`, the boxes of now, and the rank
//! of each code part.

use std::collections::HashMap;

use ikarita_model::StableName;

use super::{
    BOX_HEIGHT, BOX_WIDTH, HEAD_CHAR, HEAD_CHARS, HEAD_HEIGHT, HEAD_PAD, KIND_CHAR, KIND_CHARS,
    OUTSIDE_CHIP, OUTSIDE_HEIGHT, OUTSIDE_PAD, OUTSIDE_SIGN, OUTSIDE_WIDTH, PATH_CHAR, PATH_CHARS,
    PATH_HEIGHT, PATH_LEAST, PATH_MOST, PATH_PAD, PATH_SIGN, text_width,
};
use crate::levels::{Band, LevelPicture, PictureBox};

/// One box of the level, or the box of the open part.
#[derive(Clone, Debug)]
pub(super) struct Item {
    pub part: StableName,
    pub band: Band,
    pub removed: bool,
    /// A box of now (08a); else a box of the change view only.
    pub now: bool,
    /// The box of the open part, or the head of the frame.
    pub open: bool,
    /// A box of the path row (20b).
    pub path: bool,
    /// The rank of a code part of now; 0 for each other box.
    pub rank: usize,
    /// A part with the role `outside` (21d).
    pub outside: bool,
    /// A part in the open folder at the top (33c, D839).
    pub held: bool,
    pub width: f64,
    pub height: f64,
}

/// One line: the numbers of its two boxes. "from uses to".
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    pub from: usize,
    pub to: usize,
    pub removed: bool,
}

/// The boxes and lines of one level, in the order of 08a.
#[derive(Clone, Debug)]
pub(super) struct Level {
    /// The boxes by part, then the box of the open part, when a part is
    /// open.
    pub items: Vec<Item>,
    /// The lines by `from`, then `to`.
    pub edges: Vec<Edge>,
    /// The number of the box of the open part, or of the head.
    pub open: Option<usize>,
    /// The boxes of the path row from the left: their numbers, names and
    /// texts (20b).
    pub path: Vec<(usize, Option<StableName>, String)>,
    /// The text of the head, when the picture has one.
    pub head: Option<String>,
    /// The least height of the frame: the block of the quiet boxes needs it
    /// (33a, D759).
    pub least: f64,
    /// The path and the name of the open folder at the top (33c, D839).
    pub holder: Option<(String, String)>,
}

impl Level {
    /// The level of a picture. A box of a part that already has a box, a
    /// box of the open part, and a line that breaks a rule of 08a (an end
    /// with no box, the open part at an end, the same part at both ends, a
    /// second line of one pair) are left out. A line to or from a removed
    /// box is removed.
    pub(super) fn new(picture: &LevelPicture) -> Self {
        let mut boxes: Vec<_> = picture
            .boxes
            .iter()
            .filter(|item| picture.open.as_ref() != Some(&item.part))
            .collect();
        // A duplicate keeps the first by (part, band, removed), so the
        // result does not depend on the order of the input.
        boxes.sort_by(|a, b| (&a.part, a.band, a.removed).cmp(&(&b.part, b.band, b.removed)));
        boxes.dedup_by(|a, b| a.part == b.part);
        let holder = picture.holder.as_ref();
        let is_held = |part| holder.is_some_and(|holder| holder.parts.contains(part));
        let mut items: Vec<Item> = boxes
            .iter()
            .map(|item| {
                let (width, height) = outside_size(picture, item);
                Item {
                    part: item.part.clone(),
                    band: item.band,
                    removed: item.removed,
                    now: false,
                    open: false,
                    path: false,
                    rank: 0,
                    outside: item.outside,
                    held: is_held(&item.part),
                    width,
                    height,
                }
            })
            .collect();
        let number: HashMap<&StableName, usize> = boxes
            .iter()
            .enumerate()
            .map(|(at, item)| (&item.part, at))
            .collect();
        let mut edges: Vec<Edge> = picture
            .lines
            .iter()
            .filter_map(|line| {
                let from = *number.get(&line.from)?;
                let to = *number.get(&line.to)?;
                let removed = line.removed || items[from].removed || items[to].removed;
                (from != to).then_some(Edge { from, to, removed })
            })
            .collect();
        // The numbers of the boxes are in the order of their parts.
        edges.sort_by_key(|edge| (edge.from, edge.to, edge.removed));
        edges.dedup_by(|a, b| a.from == b.from && a.to == b.to);
        let mut has_line = vec![false; items.len()];
        for edge in edges.iter().filter(|edge| !edge.removed) {
            has_line[edge.from] = true;
            has_line[edge.to] = true;
        }
        for (item, line) in items.iter_mut().zip(has_line) {
            item.now = !item.removed && (!item.band.is_outside() || line);
        }
        // The head takes the place of the box of the open part (20b); the
        // first picture has a head too.
        let size = match &picture.head {
            Some(text) => Some((
                text_width(text, HEAD_PAD, HEAD_CHAR, HEAD_CHARS),
                HEAD_HEIGHT,
            )),
            None => picture.open.as_ref().map(|_| (BOX_WIDTH, BOX_HEIGHT)),
        };
        let open = size.map(|(width, height)| {
            let part = picture
                .open
                .clone()
                .unwrap_or_else(|| StableName::from_text(""));
            items.push(Item {
                part,
                band: Band::Code,
                removed: false,
                now: true,
                open: true,
                path: false,
                rank: 0,
                outside: false,
                held: false,
                width,
                height,
            });
            items.len() - 1
        });
        let path = picture
            .path
            .iter()
            .enumerate()
            .map(|(at, item)| {
                let width = path_width(picture, at);
                items.push(Item {
                    part: item
                        .name
                        .clone()
                        .unwrap_or_else(|| StableName::from_text("")),
                    band: Band::Code,
                    removed: false,
                    now: true,
                    open: false,
                    path: true,
                    rank: 0,
                    outside: false,
                    held: false,
                    width,
                    height: PATH_HEIGHT,
                });
                (items.len() - 1, item.name.clone(), item.text.clone())
            })
            .collect();
        let mut level = Level {
            items,
            edges,
            open,
            path,
            head: picture.head.clone(),
            least: 0.0,
            holder: holder.map(|holder| (holder.folder.path.clone(), holder.folder.name.clone())),
        };
        level.set_ranks();
        level
    }

    /// True for a code part of now (not the box of the open part, the head
    /// or a path box).
    pub(super) fn is_code_of_now(&self, at: usize) -> bool {
        let item = &self.items[at];
        item.now && !item.open && !item.path && item.band == Band::Code
    }

    /// The ranks of the code parts (08a, "The rank of a code part").
    fn set_ranks(&mut self) {
        let count = self.items.len();
        let mut targets: Vec<Vec<usize>> = vec![Vec::new(); count];
        let mut used = vec![false; count];
        for edge in self.edges.iter().filter(|edge| !edge.removed) {
            if self.is_code_of_now(edge.from) && self.is_code_of_now(edge.to) {
                // The lines are sorted, so the targets are by part.
                targets[edge.from].push(edge.to);
                used[edge.to] = true;
            }
        }
        let code: Vec<usize> = (0..count).filter(|&at| self.is_code_of_now(at)).collect();
        let ranks = visit_all(&code, &targets);
        let top = code.iter().map(|&at| ranks[at]).max().unwrap_or(0);
        for &at in &code {
            self.items[at].rank = if used[at] { ranks[at] } else { top };
        }
    }
}

/// The width of a box of the path row.
pub(crate) fn path_width(picture: &LevelPicture, at: usize) -> f64 {
    // The box of the open part has room for the sign of its mark.
    let sign = if at + 1 == picture.path.len() && picture.open.is_some() {
        PATH_SIGN
    } else {
        0.0
    };
    (text_width(&picture.path[at].text, PATH_PAD, PATH_CHAR, PATH_MOST) + sign).max(PATH_LEAST)
}

/// The size of a box; an outside box is as wide as its label needs (20b,
/// D266).
pub(crate) fn outside_size(picture: &LevelPicture, item: &PictureBox) -> (f64, f64) {
    if item.band.is_outside() {
        let width = picture
            .outside
            .binary_search_by(|(part, _, _)| part.cmp(&item.part))
            .map_or(OUTSIDE_WIDTH, |at| {
                let (_, label, word) = &picture.outside[at];
                // The kind word and the chip `outside` are never cut (D435).
                let kind = text_width(word, OUTSIDE_PAD + OUTSIDE_SIGN, KIND_CHAR, KIND_CHARS);
                text_width(label, OUTSIDE_PAD + OUTSIDE_CHIP, PATH_CHAR, PATH_CHARS)
                    .max(kind)
                    .max(OUTSIDE_WIDTH)
            });
        (width, OUTSIDE_HEIGHT)
    } else {
        (BOX_WIDTH, BOX_HEIGHT)
    }
}

/// The state of a part in the visit of 08a.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    New,
    Visiting,
    Done,
}

/// The visit of 08a, step 2, for each part in order, with a stack of its
/// own so that a long chain of parts does not overflow the stack of the
/// program. A line to a part that is being visited (the line that closes
/// a cycle) gives −1, so it adds nothing to the rank.
fn visit_all(order: &[usize], targets: &[Vec<usize>]) -> Vec<usize> {
    let mut state = vec![State::New; targets.len()];
    let mut rank = vec![0usize; targets.len()];
    // Each frame: the part, the next target, and r so far.
    let mut stack: Vec<(usize, usize, usize)> = Vec::new();
    for &start in order {
        if state[start] != State::New {
            continue;
        }
        state[start] = State::Visiting;
        stack.push((start, 0, 0));
        while let Some(top) = stack.len().checked_sub(1) {
            let (part, next, r) = stack[top];
            if let Some(&target) = targets[part].get(next) {
                stack[top].1 = next + 1;
                match state[target] {
                    // visit(T) + 1 = rank(T) + 1.
                    State::Done => stack[top].2 = r.max(rank[target] + 1),
                    // visit(T) = −1, so visit(T) + 1 = 0.
                    State::Visiting => {}
                    State::New => {
                        state[target] = State::Visiting;
                        stack.push((target, 0, 0));
                    }
                }
                continue;
            }
            let done = r;
            stack.pop();
            state[part] = State::Done;
            rank[part] = done;
            if let Some((_, _, parent_r)) = stack.last_mut() {
                *parent_r = (*parent_r).max(done + 1);
            }
        }
    }
    rank
}
