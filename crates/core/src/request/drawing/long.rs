//! The pictures with a long list: its rows are in as many columns as show the
//! picture the largest.

use super::Drawing;
use crate::levels::{LevelPicture, PictureBox};
use crate::request::shapes::Rect;
use crate::request::{Item, Repository, Request, inside, outside, repository};

impl<'a> Drawing<'a> {
    /// The drawing in one column, or for a long list in as many as show it the
    /// largest.
    pub(super) fn largest(draw: impl Fn(usize) -> Self, is_long: bool) -> Self {
        let mut best = draw(1);
        for columns in (2..=inside::COLUMNS).take_while(|_| is_long) {
            let own = draw(columns);
            if own.zoom() > best.zoom() {
                best = own;
            }
        }
        best
    }

    /// The first picture of a repository (33j).
    pub(super) fn of_repository(
        picture: &'a LevelPicture,
        request: &'a Request,
        items: &'a [Item],
        own: &'a Repository,
        all: bool,
        columns: usize,
    ) -> Self {
        let mut layout = repository::layout(items, request, picture, columns);
        let (boxes, middles) = Drawing::ends_of(picture, request, &layout, all);
        let services = own.services.as_ref();
        let is_row = |item: &&PictureBox| services.is_some_and(|own| own.has(&item.part));
        let (rows, boxes): (Vec<_>, Vec<_>) = boxes.into_iter().partition(is_row);
        let place = |frame: &Rect| outside::place(picture, &boxes, &middles, frame, &request.notes);
        let outside = repository::outside_boxes(&layout, services, &rows, place);
        layout
            .groups
            .extend(services.and_then(|own| own.group(&outside)));
        Drawing {
            picture,
            request,
            layout,
            outside,
            all,
        }
    }
}
