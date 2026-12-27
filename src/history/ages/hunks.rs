//! The hunks of `git diff -U0` and the lines of a range at `HEAD` (13b,
//! "Changes that are not committed", step 4). Pure functions.

/// One hunk header `@@ -a[,b] +c[,d] @@` (a missing count is 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hunk {
    pub old_start: i64,
    pub old_count: i64,
    pub new_start: i64,
    pub new_count: i64,
}

/// Each line changed.
const ALL: Hunk = Hunk {
    old_start: 1,
    old_count: u32::MAX as i64,
    new_start: 1,
    new_count: u32::MAX as i64,
};

/// What the hunks do to a range of now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mapped {
    /// A hunk changes a line of the range, or removes lines inside it.
    Changed,
    /// The range at `HEAD`: its first line and its last line.
    At(u32, u32),
}

/// `<start>[,<count>]`.
fn start_and_count(text: &str) -> Option<(i64, i64)> {
    match text.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

/// The hunks of the output of `git diff -U0`. A line of a hunk starts with
/// `+`, `-`, ` ` or `\`, so a line that starts with `@@ -` is a header, and
/// `Binary files ` a file with no hunks: a binary one, or one that is too
/// large.
pub(crate) fn parse_hunks(diff: &[u8]) -> Vec<Hunk> {
    let text = String::from_utf8_lossy(diff);
    text.lines()
        .filter_map(|line| {
            if line.starts_with("Binary files ") {
                return Some(ALL);
            }
            let rest = line.strip_prefix("@@ -")?;
            let (old, rest) = rest.split_once(" +")?;
            let (new, _) = rest.split_once(" @@")?;
            let (old_start, old_count) = start_and_count(old)?;
            let (new_start, new_count) = start_and_count(new)?;
            Some(Hunk {
                old_start,
                old_count,
                new_start,
                new_count,
            })
        })
        .collect()
}

/// True when the output of `git diff -M` shows a rename: a header line
/// `rename from …` (a line of a hunk never starts with `r`).
pub(crate) fn shows_rename(diff: &[u8]) -> bool {
    String::from_utf8_lossy(diff)
        .lines()
        .any(|line| line.starts_with("rename from "))
}

/// True when the hunk ends before the line of now.
fn ends_before(hunk: &Hunk, line: i64) -> bool {
    if hunk.new_count > 0 {
        hunk.new_start + hunk.new_count - 1 < line
    } else {
        hunk.new_start < line
    }
}

/// The shift of a line of now to its line at `HEAD`: the sum of `b - d`
/// of the hunks that end before it.
pub(crate) fn shift(hunks: &[Hunk], line: i64) -> i64 {
    hunks
        .iter()
        .filter(|hunk| ends_before(hunk, line))
        .map(|hunk| hunk.old_count - hunk.new_count)
        .sum()
}

/// A line number, when it is one.
fn line_number(line: i64) -> Option<u32> {
    u32::try_from(line).ok().filter(|line| *line >= 1)
}

/// The range `[first, last]` of now at `HEAD`, or `Changed` (13b, step
/// 4). `None` when the result is not a line (a hunk header that git
/// never gives).
pub(crate) fn map_range(hunks: &[Hunk], first: u32, last: u32) -> Option<Mapped> {
    let (f, l) = (i64::from(first), i64::from(last));
    let changed = hunks.iter().any(|hunk| {
        let (c, d) = (hunk.new_start, hunk.new_count);
        if d > 0 {
            c <= l && c + d > f
        } else {
            f <= c && c < l
        }
    });
    if changed {
        return Some(Mapped::Changed);
    }
    let s = shift(hunks, f);
    Some(Mapped::At(line_number(f + s)?, line_number(l + s)?))
}

/// The span `[first, last]` of now at `HEAD`: each end moves by the hunks
/// before it (13b, "How many commits changed the part after that").
pub(crate) fn map_span(hunks: &[Hunk], first: u32, last: u32) -> Option<(u32, u32)> {
    let (f, l) = (i64::from(first), i64::from(last));
    let first = line_number(f + shift(hunks, f))?;
    let last = line_number(l + shift(hunks, l))?;
    (first <= last).then_some((first, last))
}

#[cfg(test)]
mod tests {
    use super::{Hunk, Mapped, map_range, map_span, parse_hunks, shows_rename};

    fn hunk(old_start: i64, old_count: i64, new_start: i64, new_count: i64) -> Hunk {
        Hunk {
            old_start,
            old_count,
            new_start,
            new_count,
        }
    }

    #[test]
    fn reads_the_hunk_headers() {
        let diff = b"diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -2 +2 @@ fn a\n-a\n+b\n@@ -5,0 +6,2 @@\n+@@ -9 +9 @@\n+c\n@@ -10,3 +11,0 @@\n-x\n";
        assert_eq!(
            parse_hunks(diff),
            [hunk(2, 1, 2, 1), hunk(5, 0, 6, 2), hunk(10, 3, 11, 0)]
        );
        assert!(!shows_rename(diff));
        assert!(shows_rename(
            b"similarity index 100%\nrename from a\nrename to b\n"
        ));
    }

    #[test]
    fn a_file_with_no_hunks_changed_in_each_line() {
        let diff = b"diff --git a/x b/x\nindex 1..2 100644\nBinary files a/x and b/x differ\n";
        let hunks = parse_hunks(diff);
        assert_eq!(map_range(&hunks, 7, 9), Some(Mapped::Changed));
        assert_eq!(map_range(&hunks, 1, 1), Some(Mapped::Changed));
    }

    #[test]
    fn a_range_and_the_hunks_around_it() {
        // Two lines added above: the range moves up by two at HEAD.
        assert_eq!(map_range(&[hunk(0, 0, 1, 2)], 3, 4), Some(Mapped::At(1, 2)));
        // Lines removed above.
        assert_eq!(map_range(&[hunk(1, 3, 0, 0)], 2, 2), Some(Mapped::At(5, 5)));
        // A hunk after the range does not move it.
        assert_eq!(map_range(&[hunk(9, 1, 9, 1)], 2, 3), Some(Mapped::At(2, 3)));
        // A changed line inside, or at an end.
        assert_eq!(map_range(&[hunk(3, 1, 3, 1)], 2, 4), Some(Mapped::Changed));
        assert_eq!(map_range(&[hunk(1, 0, 2, 3)], 4, 6), Some(Mapped::Changed));
        // Lines removed between two lines of the range.
        assert_eq!(map_range(&[hunk(2, 1, 1, 0)], 1, 2), Some(Mapped::Changed));
        // Lines removed after the last line, or before the first.
        assert_eq!(map_range(&[hunk(3, 1, 2, 0)], 1, 2), Some(Mapped::At(1, 2)));
        assert_eq!(map_range(&[hunk(1, 1, 0, 0)], 1, 2), Some(Mapped::At(2, 3)));
    }

    #[test]
    fn a_span_moves_each_end_by_the_hunks_before_it() {
        let hunks = [hunk(0, 0, 1, 2), hunk(5, 0, 8, 1)];
        assert_eq!(map_span(&hunks, 3, 10), Some((1, 7)));
        assert_eq!(map_span(&[], 3, 10), Some((3, 10)));
    }
}
