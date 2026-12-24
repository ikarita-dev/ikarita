//! The property test of the routes over generated pictures (20b, "The
//! tests", D258): 500 pictures from a fixed seed, with 1 to 160 boxes, 0
//! to 3 lines for each box, each band, with and without an open part, with
//! removed boxes and lines, each with a path row and a head. Each picture
//! must give no problem of the checks of 08b. A failure is a fault of the
//! routes: the seed of a failure is kept below as a fixed case.

use ikarita_model::StableName;

use super::super::checks::problems;
use super::super::places;
use super::now::drawn;
use crate::levels::{Band, LevelPicture, PathBox, PictureBox, PictureLine};

/// The generator: xorshift64, no library.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A number in `0..n`.
    fn below(&mut self, n: usize) -> usize {
        let n = u64::try_from(n.max(1)).unwrap_or(u64::MAX);
        usize::try_from(self.next() % n).unwrap_or(0)
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

const BANDS: [Band; 4] = [Band::Code, Band::Store, Band::UsesLevel, Band::UsedByLevel];

/// One generated picture.
fn picture(random: &mut Random) -> LevelPicture {
    let count = 1 + random.below(160);
    let open = random.one_in(2);
    let boxes: Vec<PictureBox> = (0..count)
        .map(|at| {
            // Mostly code; outside bands only on a picture with an open part
            // or a folder, as the core makes them.
            let band = match random.below(10) {
                0 | 1 => Band::Store,
                2 => BANDS[2],
                3 => BANDS[3],
                _ => Band::Code,
            };
            PictureBox {
                part: StableName::from_text(&format!("part:{at:03}")),
                band,
                removed: random.one_in(12),
                outside: false,
            }
        })
        .collect();
    let mut lines = Vec::new();
    for from in 0..count {
        for _ in 0..random.below(4) {
            let to = random.below(count);
            if to == from {
                continue;
            }
            let (a, b) = (&boxes[from], &boxes[to]);
            // Two outside boxes are never joined (07b).
            if a.band.is_outside() && b.band.is_outside() {
                continue;
            }
            lines.push(PictureLine {
                from: a.part.clone(),
                to: b.part.clone(),
                removed: random.one_in(10),
            });
        }
    }
    let depth = random.below(4);
    let mut path = vec![PathBox {
        name: None,
        text: "r".repeat(1 + random.below(40)),
    }];
    for step in 0..depth {
        path.push(PathBox {
            name: Some(StableName::from_text(&format!("dir:step{step}"))),
            text: "p".repeat(1 + random.below(36)),
        });
    }
    let head = "h".repeat(5 + random.below(50));
    // Outside boxes as wide as their label (D266), some wider than 172.
    let mut outside: Vec<(StableName, String, String)> = boxes
        .iter()
        .filter(|item| item.band.is_outside())
        .map(|item| {
            let label = "o".repeat(1 + random.below(36));
            (item.part.clone(), label, "w".repeat(1 + random.below(24)))
        })
        .collect();
    outside.sort();
    outside.dedup_by(|a, b| a.0 == b.0);
    LevelPicture {
        open: open.then(|| StableName::from_text("open:part")),
        boxes,
        lines,
        path,
        head: Some(head),
        outside,
        request: None,
        quiet: Vec::new(),
        holder: None,
        flow: None,
    }
}

/// The fixed seed of the test.
const SEED: u64 = 0x1ca7_2026_a6a6_0001;

/// The pictures of one quarter of the 500: the tests of the four quarters
/// run at the same time.
fn check_quarter(quarter: usize) {
    let mut random = Random(SEED);
    let mut broken = Vec::new();
    for number in 0..500 {
        let picture = picture(&mut random);
        if number % 4 != quarter {
            continue;
        }
        let placed = places(&picture);
        let mut found = problems(&placed);
        // The places of now of the structure view and the impact view
        // (D271) keep the same rules.
        if let Some(now) = &placed.now {
            found.extend(
                problems(&drawn(now))
                    .into_iter()
                    .map(|problem| format!("now: {problem}")),
            );
        }
        if !found.is_empty() {
            broken.push(format!(
                "picture {number} ({} boxes, {} lines): {}",
                picture.boxes.len(),
                picture.lines.len(),
                found[..found.len().min(3)].join("; ")
            ));
        }
    }
    assert!(
        broken.is_empty(),
        "{} of 125 pictures:\n{}",
        broken.len(),
        broken[..broken.len().min(20)].join("\n")
    );
}

#[test]
fn no_line_passes_behind_a_box_on_generated_pictures_0() {
    check_quarter(0);
}

#[test]
fn no_line_passes_behind_a_box_on_generated_pictures_1() {
    check_quarter(1);
}

#[test]
fn no_line_passes_behind_a_box_on_generated_pictures_2() {
    check_quarter(2);
}

#[test]
fn no_line_passes_behind_a_box_on_generated_pictures_3() {
    check_quarter(3);
}
