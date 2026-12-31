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
            no_heads: false,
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
        no_heads: false,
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

/// A word over a box reads as the name of the box: only a line that ends
/// there can have its word there.
#[test]
fn no_word_is_the_head_of_a_box_of_another_line() {
    let boxed = Rect {
        x: 0,
        y: 60,
        width: 200,
        height: 30,
    };
    let route = [(60, 40), (60, 58), (90, 58)];
    let taken = |no_heads| Taken {
        no_heads,
        rects: std::slice::from_ref(&boxed),
        routes: &[],
        frames: &[],
        width: 400,
    };
    let is_over = |rect: &Rect| rect.bottom() <= boxed.y && boxed.y - rect.bottom() < 12;
    let free = place("runs", &[(60, 0), (60, 58)], &taken(false));
    assert!(free.is_some());
    // The line ends at the box.
    assert!(place("runs", &route, &taken(true)).is_some());
    // The line passes over the box to a place far from it.
    let far = [(400, 50), (20, 50)];
    let rect = place("runs", &far, &taken(true));
    assert!(rect.is_none_or(|rect| !is_over(&rect)));
}
