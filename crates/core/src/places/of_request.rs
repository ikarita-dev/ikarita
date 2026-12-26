//! The places that only the picture of a request has (33a): the rows of the
//! frames, the words and the line of the request.

use ikarita_model::StableName;

use super::{Arrow, Decimal, GAP_X, PATH_HEIGHT, PathPlace, path_width};
use crate::levels::LevelPicture;

/// One row of a frame: a file or a folder with no box of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowPlace {
    /// The part of the frame.
    pub part: StableName,
    pub text: String,
    pub note: Option<String>,
    /// True for `+N more`: a click opens the folder.
    pub more: bool,
    pub x: Decimal,
    pub y: Decimal,
    pub width: Decimal,
}

/// The line of the request with its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestPlace {
    /// The box at the end of one of the `others`.
    pub part: Option<StableName>,
    pub path: String,
    pub arrow: Arrow,
    pub word: WordPlace,
    /// The lines to the other boxes whose files declare URLs (D1074).
    pub others: Vec<RequestPlace>,
}

/// The word of a line, with the start of its base line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordPlace {
    pub text: String,
    pub x: Decimal,
    pub y: Decimal,
}

/// The boxes of the path of a picture, with their middle at `middle` (20b).
pub(crate) fn path_places(picture: &LevelPicture, middle: f64, y: f64) -> Vec<PathPlace> {
    let widths: Vec<f64> = (0..picture.path.len())
        .map(|at| path_width(picture, at))
        .collect();
    let mut x = middle - (widths.iter().map(|width| width + GAP_X).sum::<f64>() - GAP_X) / 2.0;
    picture
        .path
        .iter()
        .zip(widths)
        .map(|(item, width)| {
            let place = PathPlace {
                name: item.name.clone(),
                text: item.text.clone(),
                x: Decimal::of(x),
                y: Decimal::of(y),
                width: Decimal::of(width),
                height: Decimal::of(PATH_HEIGHT),
            };
            x += width + GAP_X;
            place
        })
        .collect()
}
