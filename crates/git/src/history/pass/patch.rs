//! The hunk headers in the text of a patch of many commits (13b).

use std::collections::HashMap;

use super::super::commit_line;
use super::{all_answered, next_pair, no_answer};
use crate::GitError;

/// The hunk headers of a change of one blob into another: `None` when git
/// shows none (a binary file).
pub type Hunks = HashMap<(String, String), Option<Vec<u8>>>;

/// `<start>[,<count>]` of a hunk header: the count.
fn count(range: &str) -> Option<usize> {
    match range.split_once(',') {
        Some((_, count)) => count.parse().ok(),
        None => Some(1),
    }
}

/// The lines of a hunk after its header `@@ -a[,b] +c[,d] @@`.
fn lines_of(header: &[u8]) -> Option<usize> {
    // The words after the second `@@` are of the file: any bytes.
    let header = String::from_utf8_lossy(&header[..header.len().min(80)]);
    let mut words = header.split(' ').skip(1);
    let old = count(words.next()?.strip_prefix('-')?)?;
    let new = count(words.next()?.strip_prefix('+')?)?;
    Some(old + new)
}

/// The hunk headers in the patches of the pairs. The lines of a hunk are
/// counted and not read, because a line of a file can look like a header.
pub(super) fn read_hunks(out: &[u8], pairs: &[(&str, Option<&str>)]) -> Result<Hunks, GitError> {
    let mut found = Hunks::new();
    let mut at = None;
    let mut blobs: Option<(String, String)> = None;
    let mut lines = out.split(|byte| *byte == b'\n');
    while let Some(line) = lines.next() {
        if line.starts_with(b"@@ ") {
            let skip = lines_of(line).ok_or_else(no_answer)?;
            if let Some(blobs) = &blobs {
                let hunks = found.entry(blobs.clone()).or_default();
                let hunks = hunks.get_or_insert_default();
                hunks.extend_from_slice(line);
                hunks.push(b'\n');
            }
            for _ in 0..skip {
                lines.next();
            }
        } else if line.starts_with(b"diff --git ") {
            blobs = None;
        } else if let Some(index) = line.strip_prefix(b"index ") {
            let index = String::from_utf8_lossy(index);
            let ids = index.split(' ').next().and_then(|ids| ids.split_once(".."));
            let (old, new) = ids.ok_or_else(no_answer)?;
            blobs = Some((old.to_owned(), new.to_owned()));
            // The same change can come from two pairs: read it one time.
            found.insert((old.to_owned(), new.to_owned()), None);
        } else if commit_line(&String::from_utf8_lossy(line))
            .is_some_and(|id| id.len() == line.len())
        {
            at = next_pair(at, line, pairs)?;
            blobs = None;
        }
    }
    all_answered(at, pairs)?;
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::read_hunks;

    /// Lines of a file that look like the text of git are not read as it.
    #[test]
    fn the_lines_of_a_hunk_are_counted() {
        let commit = "0123456789012345678901234567890123456789";
        let text = format!(
            "{commit}\ndiff --git a/a b/a\nindex 1..2 100644\n--- a/a\n+++ b/a\n@@ -1 +1,3 @@ fn x() \u{e9}\n-@@ -9 +9 @@\n+{commit}\n+diff --git a/b b/b\n+index 3..4\n\\ No newline at end of file\n@@ -9,0 +12 @@\n+x\ndiff --git a/c b/c\nindex 5..6\nBinary files a/c and b/c differ\n{commit}\n"
        );
        let pairs = [(commit, None), (commit, Some("p"))];
        let hunks = read_hunks(text.as_bytes(), &pairs).expect("the hunks");
        let of = |old: &str, new: &str| hunks[&(old.to_owned(), new.to_owned())].clone();
        let first = String::from_utf8(of("1", "2").expect("hunks")).expect("a text");
        assert_eq!(first, "@@ -1 +1,3 @@ fn x() \u{e9}\n@@ -9,0 +12 @@\n");
        assert_eq!((hunks.len(), of("5", "6")), (2, None));
        assert!(read_hunks(text.as_bytes(), &pairs[..1]).is_err());
        assert!(read_hunks(b"", &pairs[..1]).is_err());
    }
}
