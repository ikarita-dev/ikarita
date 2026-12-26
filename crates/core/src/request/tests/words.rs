//! The place of the word of a line.

use crate::request::shapes::Rect;
use crate::request::words::{Taken, place};

#[test]
fn a_word_is_not_beside_another_line() {
    // Its own line goes down; another line crosses it a little below the
    // middle.
    let own = vec![(120, 0), (120, 240)];
    let other = vec![(0, 144), (240, 144)];
    let word = |routes: &[Vec<(i32, i32)>]| -> Option<Rect> {
        let taken = Taken {
            rects: &[],
            routes,
            frames: &[],
            width: 240,
        };
        place("asks", &own, &taken)
    };
    let alone = word(std::slice::from_ref(&own)).expect("a place");
    assert!(alone.y < 120 && alone.bottom() > 120, "at the middle");
    let beside = word(&[own.clone(), other]).expect("a place");
    assert!(beside.bottom() + 24 <= 144 || beside.y >= 144 + 24);
    // With no place that is far enough, the word still shows.
    let close: Vec<Vec<(i32, i32)>> = (0..6)
        .map(|at| vec![(0, at * 48), (240, at * 48)])
        .collect();
    let all: Vec<_> = close.into_iter().chain([own.clone()]).collect();
    assert!(word(&all).is_some());
}

#[test]
fn a_word_that_the_edge_would_cut_goes_to_another_place() {
    // The line is near the right edge: the first place, at its right, is
    // outside the picture.
    let own = vec![(228, 0), (228, 240)];
    let taken = Taken {
        rects: &[],
        routes: std::slice::from_ref(&own),
        frames: &[],
        width: 240,
    };
    let word = place("sends e-mails", &own, &taken).expect("a place");
    assert!(
        word.x >= 0 && word.right() <= 228,
        "at the left of its line"
    );
    // A picture with no room for the word at all has no word.
    let narrow = Taken { width: 60, ..taken };
    assert!(place("sends e-mails", &[(30, 0), (30, 240)], &narrow).is_none());
}
