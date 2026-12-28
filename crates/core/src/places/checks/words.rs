//! The rule of the words of a mark (12b, "Where a line meets a box"; 12c,
//! "A mark on a box"): no line ends under, or passes under, the word of a
//! mark or the word `description not updated` of any box, in any view, so
//! each arrow head is seen whole. The zones are the places of the words
//! that 12c gives, with the widest word that each zone can hold.

use super::Rect;
use super::route::{enters, segments};
use crate::levels::Band;
use crate::places::{Direction, LevelPlaces, LinePlace, text_width};

/// The most width of one character of the words: 10px in the monospace
/// font of the page is at most 6.2 px wide in the fonts of the list.
const CHAR: f64 = 6.2;
/// The padding (0 6 px) and the border (1 px) of a word, at each side.
const WORD_SIDES: f64 = 14.0;
/// The longest word of a mark on a box: `▲ used by · indirect`.
const MARK_CHARS: f64 = 20.0;
/// The word of the mark "description not updated".
const STALE_CHARS: f64 = 23.0;
/// The height of a word: line height 12 px and the border.
const WORD_HEIGHT: f64 = 14.0;
/// The arrow head (12b): 7.5 points long, 8.4 points wide.
const HEAD_LENGTH: f64 = 7.5;
const HEAD_HALF: f64 = 4.2;

/// What a box is, for the places of its words.
#[derive(Clone, Copy)]
enum Look {
    /// A box of a code part of the level, or the box of the open part.
    Code,
    /// A box of a data store: no word "description not updated" (D52).
    Store,
    /// An outside box (172 × 54).
    Outside,
}

/// The zones of the words that a box can carry, in the picture (12c): the
/// word of the mark is the first item of line 1, at the padding of the
/// text; the word "description not updated" is the line under a
/// description of one line (a code box), or under the label (an outside
/// box, whose padding is then 3 px at the top).
fn zones(look: Look, frame: Rect) -> Vec<Rect> {
    let zone = |left: f64, top: f64, chars: f64, height: f64| {
        let right = (left + chars * CHAR + WORD_SIDES).min(frame.width - left);
        Rect {
            x: frame.x + left,
            y: frame.y + top,
            width: right - left,
            height,
        }
    };
    match look {
        // Padding 8 px; then line 1 (14), the label (1 + 13.5 × 1.4), one
        // line of the description (1 + 11 × 1.3) and a margin of 1 px.
        Look::Code => vec![
            zone(11.0, 8.0, MARK_CHARS, WORD_HEIGHT),
            zone(11.0, 58.2, STALE_CHARS, WORD_HEIGHT),
        ],
        // Padding 17 px below the rim.
        Look::Store => vec![zone(11.0, 17.0, MARK_CHARS, WORD_HEIGHT)],
        // Line 1 at 11 px, 13 px for a store; with the word "description
        // not updated", the padding is 3 px at the top and 6 px at the
        // sides, and that word is after line 1 and the label
        // (1 + 12.5 × 1.4) and a margin of 1 px.
        Look::Outside => vec![
            zone(6.0, 3.0, MARK_CHARS, 13.0 + WORD_HEIGHT - 3.0),
            zone(6.0, 36.5, STALE_CHARS, WORD_HEIGHT),
        ],
    }
}

/// The rectangle of the arrow head of a line.
fn head(line: &LinePlace) -> Rect {
    let (x, y) = (line.arrow.x.value(), line.arrow.y.value());
    match line.arrow.direction {
        Direction::Down => Rect {
            x: x - HEAD_HALF,
            y: y - HEAD_LENGTH,
            width: 2.0 * HEAD_HALF,
            height: HEAD_LENGTH,
        },
        Direction::Up => Rect {
            x: x - HEAD_HALF,
            y,
            width: 2.0 * HEAD_HALF,
            height: HEAD_LENGTH,
        },
        Direction::Right | Direction::Left => Rect {
            x: x - HEAD_LENGTH,
            y: y - HEAD_HALF,
            width: HEAD_LENGTH,
            height: 2.0 * HEAD_HALF,
        },
    }
}

/// Each line that ends or passes under a word of a mark, as a text. Empty
/// when no line does.
#[must_use]
pub fn problems(placed: &LevelPlaces) -> Vec<String> {
    let mut all: Vec<(String, Rect)> = Vec::new();
    for item in &placed.boxes {
        // The name of the open folder at the top, after its sign (D839). The
        // lines to a box spread over its top: from 6, one can meet the name.
        if let Some(name) = &item.name {
            let lines = |part| placed.lines.iter().filter(move |line| &line.to == part);
            if placed.boxes.iter().any(|to| lines(&to.part).count() > 5) {
                continue;
            }
            let frame = Rect::of(item);
            let width = 25.0 + 9.0 * text_width(name, 0.0, 1.0, 100);
            let zone = Rect {
                x: frame.x + 11.0,
                y: frame.y + 10.0,
                width,
                height: 20.0,
            };
            all.push((item.part.to_string(), zone));
            continue;
        }
        let look = match item.band {
            Band::Code | Band::Beside => Look::Code,
            Band::Store | Band::Job => Look::Store,
            Band::UsesLevel | Band::UsedByLevel => Look::Outside,
        };
        let frame = Rect::of(item);
        for zone in zones(look, frame) {
            all.push((item.part.to_string(), zone));
        }
    }
    if let Some(open) = &placed.open_part {
        let frame = Rect {
            x: open.x.value(),
            y: open.y.value(),
            width: open.width.value(),
            height: open.height.value(),
        };
        for zone in zones(Look::Code, frame) {
            all.push((format!("{} (open)", open.part), zone));
        }
    }
    let mut problems = Vec::new();
    for line in &placed.lines {
        let name = format!("the line {} -> {}", line.from, line.to);
        let head = head(line);
        if let Some((part, _)) = all.iter().find(|(_, zone)| zone.overlaps(head)) {
            problems.push(format!(
                "{name} ends under a word of a mark of the box {part}"
            ));
            continue;
        }
        'segments: for segment in segments(&line.path).unwrap_or_default() {
            for (part, zone) in &all {
                if enters(segment, *zone) {
                    problems.push(format!(
                        "{name} passes under a word of a mark of the box {part}"
                    ));
                    break 'segments;
                }
            }
        }
    }
    problems
}
