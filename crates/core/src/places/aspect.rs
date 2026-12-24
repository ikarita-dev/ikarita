//! The width of the rows of a picture of the page (20b, "The fit in the
//! window"; D265). A picture of the page with 40 boxes or fewer gets the
//! rows of at most 1 to 12 boxes that show it largest in a stage of
//! 1200 × 800, not always rows of 6: a frame of 11 parts in rows of 6 is
//! twice as wide as high, and a window of 3 to 2 showed it at 76 %. The
//! core does not know the window (D92), so the stage is fixed. A picture of the
//! committed map keeps the rows of 08a (09b).

use super::items::Level;
use super::layout::place;
use super::rows::{LARGE_LEVEL, Row, RowKind, rows_with};
use super::{LARGEST_FIT, ROW_LIMIT};

/// The stage of 20b for which the core chooses the rows: the stage of a
/// window of 1440 × 900, 3 to 2.
pub(super) const STAGE_WIDTH: f64 = 1200.0;
pub(super) const STAGE_HEIGHT: f64 = 800.0;

/// A narrower row wins only when it shows the picture at least 5 % larger:
/// fewer rows keep the lines shorter.
const BETTER: f64 = 1.05;

/// The widest row that the page tries: two rows of 6.
const WIDEST: usize = 2 * ROW_LIMIT;

/// The rows of the boxes of now and their limit: for a picture of the page
/// (it has a path row) with 40 boxes or fewer, the limit from 1 to 12
/// with the largest fit; 6 when no other limit shows the picture 5 %
/// larger; else the rows of 08a.
pub(super) fn page_rows(level: &Level) -> (Vec<Row>, usize) {
    let rows = rows_with(level, None);
    let boxes: usize = rows
        .iter()
        .filter(|row| !matches!(row.kind, RowKind::Path | RowKind::Open))
        .map(|row| row.boxes.len())
        .sum();
    if level.path.is_empty() || boxes > LARGE_LEVEL {
        let widest = rows.iter().map(|row| row.boxes.len()).max().unwrap_or(0);
        return (rows, widest.max(ROW_LIMIT));
    }
    let mut best = (fit(level, &rows), rows, ROW_LIMIT);
    // Wider rows first: two ranks that fill one row in place of two rows
    // make a tall picture lower (08a, "The middle groups").
    for limit in (ROW_LIMIT + 1..=WIDEST).chain((1..ROW_LIMIT).rev()) {
        let rows = rows_with(level, Some(limit));
        let fit = fit(level, &rows);
        if fit > best.0 * BETTER {
            best = (fit, rows, limit);
        }
    }
    (best.1, best.2)
}

/// The scale of the picture of these rows in the stage, at most 1.5.
fn fit(level: &Level, rows: &[Row]) -> f64 {
    let placement = place(level, rows, false);
    (STAGE_WIDTH / placement.width)
        .min(STAGE_HEIGHT / placement.height)
        .min(LARGEST_FIT)
}

#[cfg(test)]
mod tests {
    use ikarita_model::StableName;

    use super::super::places;
    use crate::levels::{Band, LevelPicture, PathBox, PictureBox};

    /// A first picture of `count` code parts with no line, and its path row
    /// and head when `page` is true.
    fn picture(count: usize, page: bool, outside: &[&str]) -> LevelPicture {
        let mut boxes: Vec<PictureBox> = (0..count)
            .map(|at| PictureBox {
                part: StableName::from_text(&format!("crate:part-{at:02}")),
                band: Band::Code,
                removed: false,
                outside: false,
            })
            .collect();
        boxes.extend(outside.iter().map(|name| PictureBox {
            part: StableName::from_text(name),
            band: Band::UsedByLevel,
            removed: true,
            outside: false,
        }));
        LevelPicture {
            open: None,
            boxes,
            lines: Vec::new(),
            path: if page {
                vec![PathBox {
                    name: None,
                    text: "repo".to_owned(),
                }]
            } else {
                Vec::new()
            },
            head: page.then(|| format!("repo · {count} parts")),
            outside: outside
                .iter()
                .map(|name| (StableName::from_text(name), name.to_string(), String::new()))
                .collect(),
            request: None,
            quiet: Vec::new(),
            holder: None,
            flow: None,
        }
    }

    /// The number of boxes of the band `code` in each row, from the top.
    fn rows(picture: &LevelPicture) -> Vec<usize> {
        let placed = places(picture);
        let mut rows: Vec<usize> = Vec::new();
        for item in placed.boxes.iter().filter(|item| item.band == Band::Code) {
            if rows.len() <= item.row {
                rows.resize(item.row + 1, 0);
            }
            rows[item.row] += 1;
        }
        rows.retain(|&count| count > 0);
        rows
    }

    #[test]
    fn a_page_picture_of_11_parts_has_rows_that_fit_a_stage_of_3_to_2() {
        // Rows of 6 make a picture twice as wide as high; rows of 4 show
        // it larger in 1200 × 800.
        assert_eq!(rows(&picture(11, true, &[])), [4, 4, 3]);
    }

    #[test]
    fn a_picture_of_the_committed_map_keeps_rows_of_6() {
        assert_eq!(rows(&picture(11, false, &[])), [6, 5]);
    }

    #[test]
    fn a_small_page_picture_keeps_one_row_when_it_fits_almost_as_large() {
        assert_eq!(rows(&picture(3, true, &[])), [3]);
    }

    #[test]
    fn an_outside_box_is_as_wide_as_its_label() {
        let long = "crate:a-name-of-twenty-six";
        let placed = places(&picture(2, true, &["crate:x", long]));
        let width = |name: &str| {
            placed
                .boxes
                .iter()
                .find(|item| item.part.as_str() == name)
                .map(|item| item.width.value())
        };
        assert_eq!(width("crate:x"), Some(172.0));
        // 36 + 74 for the chip `outside` + 7.8 × 26 characters (D435).
        assert_eq!(width(long), Some(312.8));
    }
}
