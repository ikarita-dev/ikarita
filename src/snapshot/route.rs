//! The route of a line in a snapshot (14a, "The levels"): the path of 08b with relative steps, which the browser draws the same. Its numbers are small, so the page of a large repository is much smaller.

/// The path with a relative step for each one after the start: `M420 504h210q6 0 6-6v1`.
/// A path that is not in the form of 08b stays as it is.
pub(super) fn short(path: &str) -> String {
    relative(path).unwrap_or_else(|| path.to_owned())
}

fn relative(path: &str) -> Option<String> {
    let mut out = String::with_capacity(path.len() / 2);
    let mut at = (0, 0);
    let starts = path.match_indices(|letter: char| letter.is_ascii_alphabetic());
    let starts: Vec<usize> = starts.map(|(at, _)| at).collect();
    for (number, &start) in starts.iter().enumerate() {
        let end = starts.get(number + 1).copied().unwrap_or(path.len());
        let words = path[start + 1..end].split([' ', ',']);
        let words = words.filter(|word| !word.is_empty());
        let mut points: Vec<i64> = words.map(tenths).collect::<Option<_>>()?;
        let letter = path[start..].chars().next()?;
        match letter {
            'M' => {
                out.push('M');
                push(&mut out, &points);
                at = pair(&points)?;
                continue;
            }
            'H' => points.push(at.1),
            'V' => points.insert(0, at.0),
            'L' | 'Q' | 'C' => {}
            _ => return None,
        }
        let end = pair(&points)?;
        for point in points.chunks_mut(2) {
            point[0] -= at.0;
            *point.get_mut(1)? -= at.1;
        }
        match (letter, points.as_slice()) {
            ('Q' | 'C', _) => {
                out.push(letter.to_ascii_lowercase());
                push(&mut out, &points);
            }
            (_, &[x, 0]) => {
                out.push('h');
                push(&mut out, &[x]);
            }
            (_, &[0, y]) => {
                out.push('v');
                push(&mut out, &[y]);
            }
            _ => {
                out.push('l');
                push(&mut out, &points);
            }
        }
        at = end;
    }
    Some(out)
}

/// The last point of a step.
fn pair(points: &[i64]) -> Option<(i64, i64)> {
    match points {
        [.., x, y] => Some((*x, *y)),
        _ => None,
    }
}

/// The tenths of a number of 08b: `402.2` is 4022.
fn tenths(word: &str) -> Option<i64> {
    let (whole, digit) = word.split_once('.').unwrap_or((word, "0"));
    let size = whole.trim_start_matches('-').parse::<i64>().ok()? * 10;
    let size = size + i64::from(digit.parse::<u8>().ok().filter(|digit| *digit < 10)?);
    Some(if word.starts_with('-') { -size } else { size })
}

/// The numbers, with a space only where the browser needs one.
fn push(out: &mut String, points: &[i64]) {
    for (number, &point) in points.iter().enumerate() {
        if number > 0 && point >= 0 {
            out.push(' ');
        }
        if point < 0 {
            out.push('-');
        }
        let (whole, digit) = (point.unsigned_abs() / 10, point.unsigned_abs() % 10);
        if whole > 0 || digit == 0 {
            out.push_str(&whole.to_string());
        }
        if digit > 0 {
            out.push('.');
            out.push_str(&digit.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::short;

    #[test]
    fn each_step_starts_at_the_end_of_the_one_before() {
        for (path, wanted) in [
            (
                "M420 504L630 504Q636 504 636 498L636 499",
                "M420 504h210q6 0 6-6v1",
            ),
            (
                "M402.2 298C402.2 321 478.6 321 478.6 344L478.6 456",
                "M402.2 298c0 23 76.4 23 76.4 46v112",
            ),
            ("M12 156H101V7", "M12 156h89v-149"),
            ("M1 1L1.5 0.5M9 9L8 10", "M1 1l.5-.5M9 9l-1 1"),
            ("", ""),
            // An unknown step: the path stays.
            ("M1 1A2 2 0 0 1 3 3", "M1 1A2 2 0 0 1 3 3"),
        ] {
            assert_eq!(short(path), wanted, "{path}");
        }
    }
}
