//! The order of the bands of a picture (08a, "The order of the rows";
//! 21d, "Where the boxes are").

use crate::levels::{Band, LevelPicture, PictureBox};
use crate::places::checks::rows_of_now;
use crate::places::places;
use crate::tests::maps::stable;

/// 21d, "Where the boxes are": the jobs are the first rows of the frame;
/// the band `store` has two groups, the data, then the outside services,
/// each by part and in its own rows.
#[test]
fn the_jobs_are_first_and_the_band_store_has_the_data_then_the_outside_services() {
    let item = |part: &str, outside: bool| PictureBox {
        part: stable(part),
        band: Band::Store,
        removed: false,
        outside,
    };
    let mut boxes = vec![item("crate:a", false)];
    boxes[0].band = Band::Code;
    boxes.extend(["service:a", "service:b", "service:c"].map(|part| item(part, true)));
    // `t1:` and `t2:` sort after `service:`: the group, not the name, puts
    // them first.
    boxes.extend(["d1:a", "t1:a", "t2:a", "t2:b"].map(|part| item(part, false)));
    let mut job = item("cron-trigger:a", false);
    job.band = Band::Job;
    boxes.push(job);
    let picture = LevelPicture {
        open: None,
        boxes,
        lines: Vec::new(),
        path: Vec::new(),
        head: None,
        outside: Vec::new(),
        request: None,
        quiet: Vec::new(),
        holder: None,
        flow: None,
    };
    let mut found = rows_of_now(&places(&picture));
    for row in &mut found {
        row.sort();
    }
    assert_eq!(
        found,
        [
            vec!["cron-trigger:a"],
            vec!["crate:a"],
            vec!["d1:a", "t1:a", "t2:a", "t2:b"],
            vec!["service:a", "service:b", "service:c"],
        ]
    );
}
