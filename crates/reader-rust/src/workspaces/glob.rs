//! The patterns of `members` in a `[workspace]` (04a): `*`, `?`, `[…]` and
//! `**`, name by name of a path.

/// True when the text is a pattern and not the name of one folder.
pub(crate) fn is_pattern(text: &str) -> bool {
    text.contains(['*', '?', '['])
}

/// True when the pattern names the folder. Both are relative to the root of
/// the workspace, with `/`.
pub(crate) fn matches(pattern: &str, folder: &str) -> bool {
    let pattern: Vec<&str> = names(pattern).collect();
    let folder: Vec<&str> = names(folder).collect();
    fits(&pattern, &folder, &|name| *name == "**", &|name, folder| {
        let folder: Vec<char> = folder.chars().collect();
        fits(&pieces(name), &folder, &|one| *one == Piece::Any, &takes)
    })
}

fn names(text: &str) -> impl Iterator<Item = &str> {
    text.split('/')
        .filter(|name| !name.is_empty() && *name != ".")
}

/// True when the pattern takes all the items. Only the last piece that
/// takes any number of items is tried again: more are never necessary, so a
/// long pattern stays fast.
fn fits<P, I>(
    pattern: &[P],
    items: &[I],
    any: &dyn Fn(&P) -> bool,
    takes: &dyn Fn(&P, &I) -> bool,
) -> bool {
    let (mut at, mut item) = (0, 0);
    let mut again: Option<(usize, usize)> = None;
    while let Some(value) = items.get(item) {
        match pattern.get(at) {
            Some(piece) if any(piece) => {
                again = Some((at, item));
                at += 1;
            }
            Some(piece) if takes(piece, value) => {
                at += 1;
                item += 1;
            }
            _ => {
                let Some((piece, from)) = again else {
                    return false;
                };
                again = Some((piece, from + 1));
                at = piece + 1;
                item = from + 1;
            }
        }
    }
    pattern.get(at..).is_some_and(|rest| rest.iter().all(any))
}

/// A piece of a pattern for one name.
#[derive(Debug, PartialEq, Eq)]
enum Piece {
    Any,
    One,
    Letter(char),
    /// The ranges, and true when the set takes each other letter.
    Set(Vec<(char, char)>, bool),
}

fn takes(piece: &Piece, letter: &char) -> bool {
    match piece {
        Piece::Any | Piece::One => true,
        Piece::Letter(own) => own == letter,
        Piece::Set(ranges, not) => {
            ranges
                .iter()
                .any(|(from, to)| (from..=to).contains(&letter))
                != *not
        }
    }
}

fn pieces(name: &str) -> Vec<Piece> {
    let letters: Vec<char> = name.chars().collect();
    let mut rest = letters.as_slice();
    let mut made = Vec::new();
    while let Some((first, after)) = rest.split_first() {
        rest = after;
        made.push(match first {
            '*' => Piece::Any,
            '?' => Piece::One,
            '[' => match set(after) {
                Some((piece, left)) => {
                    rest = left;
                    piece
                }
                None => Piece::Letter('['),
            },
            letter => Piece::Letter(*letter),
        });
    }
    made
}

/// The set after a `[`, and the letters after its `]`. The first letter of
/// a set can be `]`.
fn set(letters: &[char]) -> Option<(Piece, &[char])> {
    let not = letters.first() == Some(&'!');
    let letters = letters.get(usize::from(not)..)?;
    let end = 1 + letters.iter().skip(1).position(|at| *at == ']')?;
    let (mut inside, after) = letters.split_at(end);
    let mut ranges = Vec::new();
    while let Some((first, rest)) = inside.split_first() {
        if let ['-', last, left @ ..] = rest {
            ranges.push((*first, *last));
            inside = left;
        } else {
            ranges.push((*first, *first));
            inside = rest;
        }
    }
    Some((Piece::Set(ranges, not), after.get(1..)?))
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn a_pattern_names_the_folders_that_cargo_takes() {
        for (pattern, folder, expected) in [
            ("crates/*", "crates/a", true),
            ("crates/*", "crates/a/b", false),
            ("crates/*", "crates", false),
            ("./crates/*/", "crates/a", true),
            ("crates/a-*", "crates/a-b", true),
            ("crates/a?", "crates/ab", true),
            ("crates/a?", "crates/a", false),
            ("crates/[a-c]x", "crates/bx", true),
            ("crates/[!a-c]x", "crates/bx", false),
            ("crates/[]]", "crates/]", true),
            ("crates/[a", "crates/a", false),
            ("**", "a/b", true),
            ("a/**", "a", true),
            ("a/**/c", "a/b/b/c", true),
            ("a/**/c", "a/b/b/d", false),
            ("a*b*c", "axxbyybzc", true),
        ] {
            assert_eq!(matches(pattern, folder), expected, "{pattern} {folder}");
        }
    }
}
