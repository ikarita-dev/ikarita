//! The conflict marks of git in the files of a tree (29a, D985): some parsers read such a file with no error, and the parts of one side go from the map.

use std::fs;

use ikarita_model::Tree;

/// The largest file that the search reads.
const LARGEST: u64 = 1024 * 1024;

/// The first of the files with conflict marks of git.
pub(super) fn conflict<'a>(tree: &Tree, files: &'a [String]) -> Option<&'a str> {
    files.iter().map(String::as_str).find(|path| {
        let file = tree.root.join(path);
        fs::symlink_metadata(&file).is_ok_and(|meta| meta.is_file() && meta.len() <= LARGEST)
            && fs::read(&file).is_ok_and(|bytes| has_marks(&bytes))
    })
}

fn has_marks(bytes: &[u8]) -> bool {
    let has = |mark: &[u8]| {
        bytes
            .split(|byte| *byte == b'\n')
            .any(|line| line.starts_with(mark))
    };
    has(b"<<<<<<< ") && has(b">>>>>>> ")
}

#[cfg(test)]
mod tests {
    use super::has_marks;

    #[test]
    fn only_both_marks_at_the_start_of_a_line_are_a_conflict() {
        assert!(has_marks(b"<<<<<<< HEAD\na\n=======\nb\n>>>>>>> other\n"));
        assert!(!has_marks(b"  <<<<<<< HEAD\n>>>>>>> other\n"));
        assert!(!has_marks(b"<<<<<<< HEAD\n"));
        assert!(!has_marks(b"Title\n=======\n"));
    }
}
