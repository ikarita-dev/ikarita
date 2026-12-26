//! The rules of the speed tests (16b, D800 to D802), as numbers in and
//! findings out. The work is in seconds of the processor.

/// The small and the large tree of a language: 4 times the files.
pub const SMALL: usize = 250;
pub const LARGE: usize = 1_000;

/// The most that the work of a language may grow from the small to the
/// large tree. Work in step with the files grows about 4 times on a machine
/// that starts the tool fast, and less on another one, since the start is in
/// both: up to 4.19 on the ARM runner of CI. The real fault that this test
/// found, a square in the PHP map, grew 6.26 times (D800).
pub const GROWTH: f64 = 5.0;

/// The most that a language may take of its usual share: its work divided
/// by the work of the other languages, on the same machine. On each kind of
/// runner of CI, a share was 0.79 to 1.20 of the usual one (D800).
pub const SHARE: f64 = 1.5;

/// The most that the work of all, or of the pages, may take of its usual
/// number of fixed works. A machine changes this number more than a share:
/// up to 2 times between the fast and the slow cores of one computer.
pub const FIXED: f64 = 2.5;

/// The rounds before a finding counts. A round with no finding ends the
/// test, so sound code on a quiet machine needs one.
pub const ROUNDS: usize = 6;

/// The least work of the runs of one kind. Another program can only add
/// to the work of a run, so the least is the nearest to the real one.
#[derive(Clone, Copy)]
pub struct Least(pub f64);

impl Least {
    pub const NONE: Least = Least(f64::INFINITY);

    pub fn add(&mut self, work: f64) {
        self.0 = self.0.min(work);
    }
}

/// The work of one language, with its usual share.
#[derive(Clone, Copy)]
pub struct Work {
    pub name: &'static str,
    pub usual: f64,
    pub small: Least,
    pub large: Least,
}

/// One number against its limit, as the log shows it.
pub struct Line {
    pub text: String,
    pub over: bool,
    /// Above 5/6 of the limit: it passes here, and another machine can fail.
    pub near: bool,
}

pub fn line(what: &str, times: f64, limit: f64) -> Line {
    Line {
        text: format!("{what}: {times:.2} (at most {limit})"),
        over: times > limit,
        near: times > limit * 5.0 / 6.0,
    }
}

/// The growth and the share of each language, and all of them against the
/// fixed work; `usual` is the usual number of fixed works.
pub fn languages(works: &[Work], fixed: Least, usual: f64) -> Vec<Line> {
    let all: f64 = works.iter().map(|work| work.large.0).sum();
    let mut lines = Vec::new();
    for work in works {
        let (name, small, large) = (work.name, work.small.0, work.large.0);
        lines.push(line(
            &format!("{name}, growth ({small:.2} s to {large:.2} s)"),
            large / small,
            GROWTH,
        ));
        lines.push(line(
            &format!("{name}, of its usual share"),
            large / (all - large) / work.usual,
            SHARE,
        ));
    }
    lines.push(line(
        &format!(
            "all languages, of their usual fixed works ({:.2} s)",
            fixed.0
        ),
        all / fixed.0 / usual,
        FIXED,
    ));
    lines
}

/// Works like the real ones: a start of 0.1 s, then work in step with the
/// files, on a machine that is `machine` times slower.
#[cfg(test)]
fn sound(machine: f64) -> Vec<Work> {
    let full = [0.6, 1.3, 0.5, 1.0, 1.1, 1.3, 1.2];
    let all: f64 = full.iter().sum();
    full.iter()
        .map(|large| Work {
            name: "a",
            usual: large / (all - large),
            small: Least((0.1 + (large - 0.1) / 4.0) * machine),
            large: Least(large * machine),
        })
        .collect()
}

#[cfg(test)]
fn found(works: &[Work], machine: f64) -> Vec<String> {
    let lines = languages(works, Least(0.5 * machine), 14.0);
    let over = lines.into_iter().filter(|line| line.over);
    over.map(|line| line.text).collect()
}

#[test]
fn a_number_near_its_limit_is_marked_and_passes() {
    // The way of an address in Next.js had 1.46 here and 1.70 on a runner.
    let marks = [1.2, 1.46, 1.6].map(|times| line("a", times, SHARE));
    assert_eq!(marks.each_ref().map(|line| line.near), [false, true, true]);
    assert_eq!(marks.each_ref().map(|line| line.over), [false, false, true]);
}

#[test]
fn a_slower_machine_gives_no_finding() {
    for machine in [1.0, 4.0, 20.0] {
        assert_eq!(found(&sound(machine), machine), Vec::<String>::new());
    }
}

#[test]
fn work_that_grows_with_the_square_is_found() {
    let mut works = sound(4.0);
    // The rule takes as long as the rest on the large tree, and 16 times
    // less on the small one.
    let more = works[6].large.0;
    works[6].small.0 += more / 16.0;
    works[6].large.0 += more;
    let found = found(&works, 4.0);
    assert!(
        found.iter().any(|text| text.contains("growth")),
        "{found:?}"
    );
}

#[test]
fn one_language_that_is_two_times_slower_is_found_by_its_share() {
    for at in 0..7 {
        let mut works = sound(4.0);
        works[at].small.0 *= 2.0;
        works[at].large.0 *= 2.0;
        let found = found(&works, 4.0);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("share"), "{found:?}");
    }
}

#[test]
fn only_the_fixed_work_sees_that_each_language_is_slower() {
    let slower = |times: f64| {
        let mut works = sound(4.0);
        for work in &mut works {
            work.small.0 *= times;
            work.large.0 *= times;
        }
        found(&works, 4.0)
    };
    assert_eq!(slower(2.0), Vec::<String>::new(), "no test sees this");
    assert_eq!(slower(3.0).len(), 1);
}
