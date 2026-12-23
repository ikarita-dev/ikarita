/// The packages of the inline metadata of a script, with their lines: the
/// key `dependencies` of the block `# /// script` … `# ///`.
pub(super) fn dependencies(source: &str) -> Vec<(String, u32)> {
    let Some(at) = source
        .lines()
        .position(|line| line.trim_end() == "# /// script")
    else {
        return Vec::new();
    };
    let mut inside = false;
    let mut found = Vec::new();
    for (line, number) in source.lines().zip(1_u32..).skip(at + 1) {
        let Some(text) = line.strip_prefix('#') else {
            break;
        };
        let text = text.trim();
        if text == "///" {
            break;
        }
        if text.starts_with("dependencies") {
            inside = true;
        }
        if !inside {
            continue;
        }
        let list = text.split_once('[').map_or(text, |(before, rest)| {
            if before.starts_with("dependencies") {
                rest
            } else {
                text
            }
        });
        // An extra (`celery[redis]`) is inside the quotes.
        for (at, piece) in list.split(['"', '\'']).enumerate() {
            if at % 2 == 1 {
                found.push((piece.to_owned(), number));
            } else if piece.contains(']') {
                return found;
            }
        }
    }
    found
}
