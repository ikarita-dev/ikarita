use super::{TOKENS, count};

#[test]
fn each_kind_of_token_counts() {
    assert_eq!(count(b""), 0);
    assert_eq!(count(b"package g\n"), 2);
    // A number of a plain form is one, a `.` one.
    assert_eq!(count(b"x := 1.5e3"), 6);
    assert_eq!(count(b"fmt.Println(a)"), 6);
    // The text of comments and strings counts as code.
    assert_eq!(count(b"s := \"a \\\" // b\" + `raw\n/* x */` + 'r'"), 31);
    assert_eq!(count(b"// a \"comment\n/* a\n`block` */ f()"), 19);
    // Each character that is not ASCII is one.
    assert_eq!(count("é := \"日本\"".as_bytes()), 9);
}

#[test]
fn the_count_is_never_lower_than_the_tokens_of_go() {
    // `1,` is two tokens; an operator of two bytes counts two.
    assert_eq!(count("1,".repeat(1000).as_bytes()), 2000);
    assert_eq!(count(b"a<<=b&&c"), 8);
}

#[test]
fn a_string_counts_at_least_its_leaves_in_the_tree_of_tree_sitter() {
    // tree-sitter: two quotes and a text, and for each escape sequence a
    // leaf of the escape and a leaf of the text after it.
    assert_eq!(count(br#""""#), 4);
    assert_eq!(count(br#""a\n\t""#), 9);
    assert_eq!(count(br#""\"""#), 7);
    assert_eq!(count(b"`\\n`"), 6);
    assert_eq!(count(b"` `"), 4);
    assert_eq!(count(br"'\x41'"), 6);
}

#[test]
fn a_valid_escape_sequence_counts_two() {
    // One leaf in a string; the `\` and a word outside a string.
    for escape in [r"\x1f", r"\u00e9", r"\U0001F600", r"\101", r"\n", r"\1"] {
        assert_eq!(count(escape.as_bytes()), 2, "{escape}");
    }
    // `\x41` and the number `420`.
    assert_eq!(count(br"\x41420"), 2);
    // A bindata file of 2.7 MiB is under the limit.
    let data = r"\x1f\x8b\x08\x00".repeat(170_000);
    let file = format!("package p\n\nvar _x = []byte(\"{data}\")\n");
    assert!(file.len() > 2_700_000, "{}", file.len());
    assert!(count(file.as_bytes()) < TOKENS);
}

#[test]
fn a_word_that_starts_with_a_digit_counts_its_numbers() {
    // tree-sitter splits it into numbers and an identifier.
    assert_eq!(count(b"0x1f 0b101 0o17 017 42 1e9"), 6);
    assert_eq!(count(b"0b12a"), 3);
    assert_eq!(count(b"08"), 2);
    assert_eq!(count("1i".repeat(1000).as_bytes()), 2000);
    // An escape sequence or a rune can take the start of a word.
    assert_eq!(count(br"\n1e1e"), 4);
    assert_eq!(count(b"'a1i2i"), 6);
}

/// The leaves of the tree of tree-sitter for the text.
fn leaves(text: &str) -> usize {
    let (real, missing) = leaves_and_missing(text);
    real + missing
}

/// The leaves of the tree of tree-sitter that have text, and the leaves
/// that the recovery from an error added with no text (`MISSING`).
fn leaves_and_missing(text: &str) -> (usize, usize) {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_go::LANGUAGE.into())
        .expect("the language of Go");
    let tree = parser.parse(text, None).expect("a tree");
    let mut cursor = tree.walk();
    let mut found = (0, 0);
    loop {
        let node = cursor.node();
        if node.child_count() == 0 && node.is_missing() {
            found.1 += 1;
        } else if node.child_count() == 0 {
            found.0 += 1;
        }
        if cursor.goto_first_child() || cursor.goto_next_sibling() {
            continue;
        }
        loop {
            if !cursor.goto_parent() {
                return found;
            }
            if cursor.goto_next_sibling() {
                break;
            }
        }
    }
}

/// A small generator of numbers, the same on each run.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % n as u64).unwrap_or(0)
    }

    fn text(&mut self, pieces: &[&str], most: usize) -> String {
        (0..self.below(most + 1))
            .map(|_| pieces[self.below(pieces.len())])
            .collect()
    }
}

/// The pieces of strings: text, and each kind of escape sequence.
const STRING: [&str; 18] = [
    "\\x1f\\x8b",
    "\\1234",
    "\\x414243",
    "a",
    " ",
    "日",
    "é",
    "0",
    "'",
    "`",
    "%",
    "\\n",
    "\\\\",
    "\\\"",
    "\\x41",
    "\\101",
    "\\u00e9",
    "\\U0001F600",
];

/// The pieces of raw strings: each byte but the back quote.
const RAW: [&str; 8] = ["a", " ", "日", "\\", "\"", "'", "\n", "\\n"];

/// The runes: one character or one escape sequence.
const RUNE: [&str; 9] = [
    "a",
    "日",
    "\"",
    "\\n",
    "\\'",
    "\\x41",
    "\\101",
    "\\u00e9",
    "\\U0001F600",
];

#[test]
fn the_count_is_never_below_the_leaves_of_tree_sitter() {
    let mut random = Random(7);
    for _ in 0..3_000 {
        let literals: Vec<String> = (0..1 + random.below(4))
            .map(|_| match random.below(3) {
                0 => format!("\"{}\"", random.text(&STRING, 12)),
                1 => format!("`{}`", random.text(&RAW, 12)),
                _ => format!("'{}'", RUNE[random.below(RUNE.len())]),
            })
            .collect();
        let text = format!("package p\n\nvar x = f({})\n", literals.join(", "));
        let (ours, theirs) = (count(text.as_bytes()), leaves(&text));
        assert!(ours >= theirs, "{ours} < {theirs}: {text:?}");
    }
}

/// The pieces of text with errors: the recovery of tree-sitter can read
/// the text of a comment or of a string as code.
const BROKEN: [&str; 35] = [
    "0b12a",
    "1i2i3",
    "08a",
    "0b120b1",
    "1e9",
    "0x0794",
    "1i1i1i1i",
    "\\x0b12a1i2i",
    "\\x41",
    "\\x4142",
    "\\101",
    "\\1012",
    "\\u00e9",
    "\\U0001F600x1",
    "a",
    " ",
    "日",
    "0",
    "0x1g",
    "1e1e",
    "\\",
    "\"",
    "'",
    "`",
    "\n",
    "%",
    "\\q",
    "\\x4",
    "(",
    "}",
    "/*",
    "*/",
    "//",
    "\\n",
    "{",
];

/// In a text with errors, the count is never below the leaves that have
/// text. The recovery adds leaves with no text (`MISSING`): fewer than
/// the count, so the tree has fewer than twice the count of leaves.
fn check_text_with_errors(seed: u64, cases: usize) -> (usize, usize) {
    let mut random = Random(seed);
    let mut most = (0, 1);
    for _ in 0..cases {
        let text = format!("package p\n\nvar x = {}\n", random.text(&BROKEN, 30));
        let ours = count(text.as_bytes());
        let (real, missing) = leaves_and_missing(&text);
        assert!(ours >= real, "{ours} < {real}: {text:?}");
        assert!(ours > missing, "{ours} <= {missing} missing: {text:?}");
        if missing * most.1 > most.0 * ours {
            most = (missing, ours);
        }
    }
    most
}

#[test]
fn the_count_is_never_below_the_leaves_of_tree_sitter_in_text_with_errors() {
    check_text_with_errors(11, 5_000);
}

/// The long run: `cargo test -- --ignored`.
#[test]
#[ignore = "a long run of the test of text with errors"]
fn the_count_is_never_below_the_leaves_of_tree_sitter_in_text_with_errors_long() {
    let (missing, count) = (100..110)
        .map(|seed| check_text_with_errors(seed, 100_000))
        .max_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)))
        .unwrap_or((0, 1));
    println!("the most missing leaves: {missing} for a count of {count}");
}

/// The false refusals: each Go file under `SCAN_FOLDER` (for example the
/// module cache of Go) whose count passes the limit.
#[test]
#[ignore = "reads the files of a folder of the computer"]
fn the_count_refuses_no_real_file() {
    let Some(root) = std::env::var_os("SCAN_FOLDER") else {
        return;
    };
    let mut folders = vec![std::path::PathBuf::from(root)];
    let (mut files, mut largest) = (0, Vec::new());
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "go")
                && let Ok(bytes) = std::fs::read(&path)
                && bytes.len() <= 8 << 20
            {
                files += 1;
                largest.push((count(&bytes), bytes.len(), path.display().to_string()));
            }
        }
    }
    largest.sort();
    let refused = largest.iter().filter(|(count, ..)| *count > TOKENS).count();
    println!("{files} files, {refused} refused");
    for (count, size, path) in largest.iter().rev().take(5) {
        println!("LARGEST {count} {size} {path}");
    }
}
