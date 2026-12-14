//! Deep files on the large stack: the guard keeps each parse and walk
//! inside the stack, and a file over its limit never aborts the tool.

use super::*;
use crate::guard::tests::{FORMS, hostile};
use crate::guard::{DEPTH, too_deep};
use crate::source::LIMIT;

/// Walks one root file on the large stack: the number of occurrences, and
/// true when the file gives no fact: a limit refused it, or it has a
/// syntax error.
fn walk_on_large_stack(text: String) -> (usize, bool) {
    ikarita_model::on_large_stack("test", crate::stack::STACK, move || {
        let files = BTreeSet::from(["src/lib.rs".to_owned()]);
        let mut sources = Sources::from_texts(&[("src/lib.rs", text.as_str())]);
        let mut walker = Walker::new(&files, &mut sources);
        let found = walker.target("src/lib.rs").len();
        let not_read = !walker.syntax_errors.is_empty() || !walker.refused.is_empty();
        (found, not_read)
    })
    .expect("the thread starts")
}

fn passes(text: &str) -> bool {
    use std::str::FromStr;
    let stream = proc_macro2::TokenStream::from_str(text).expect("a token stream");
    !too_deep(stream)
}

#[test]
fn deep_files_under_the_limits_finish_on_the_large_stack() {
    let bangs = format!(
        "fn f(){{ let x = {}a; }}\nmod after {{}}\n",
        "!".repeat(3_000)
    );
    let nested = format!("{}{}", "mod a {\n".repeat(3_000), "}\n".repeat(3_000));
    let generics = format!(
        "type T = {}u8{};\nmod after {{}}\n",
        "Vec<".repeat(3_900),
        ">".repeat(3_900)
    );
    // The modules below level 64 are no parts.
    for (text, count) in [(bangs, 1), (nested, MODULE_DEPTH), (generics, 1)] {
        assert_eq!(walk_on_large_stack(text), (count, false));
    }
}

#[test]
fn each_hostile_form_just_under_the_limit_finishes_on_the_large_stack() {
    for at in 0..FORMS.len() {
        // The largest number of units that the guard lets through.
        let (mut low, mut high) = (1, 4_001);
        while high - low > 1 {
            let middle = usize::midpoint(low, high);
            if passes(&hostile(at, middle)) {
                low = middle;
            } else {
                high = middle;
            }
        }
        let text = hostile(at, low);
        assert!(passes(&text));
        // It must come back: an overflow aborts the test.
        walk_on_large_stack(text);
    }
}

#[test]
fn each_hostile_form_is_a_file_with_a_syntax_error_and_never_aborts() {
    let forms: Vec<usize> = (0..FORMS.len()).collect();
    // Four forms at a time: each text is up to 8 MiB.
    std::thread::scope(|scope| {
        for chunk in forms.chunks(FORMS.len().div_ceil(4)) {
            scope.spawn(move || {
                for &at in chunk {
                    // 400 000 units, or as many as fit in the size limit:
                    // above the measured overflow of each form without the
                    // guard (at most 384 000 units, `a @ a @ …`).
                    let unit = hostile(at, 1).len() - hostile(at, 0).len();
                    let n = ((LIMIT - 100) / unit).min(400_000);
                    let text = hostile(at, n);
                    let start: String = text.chars().take(30).collect();
                    let (_, error) = walk_on_large_stack(text);
                    assert!(error, "{start}");
                }
            });
        }
    });
    let n = 120_000;
    let attribute = format!("#[doc = {}1{}]\nmod a;\n", "(".repeat(n), ")".repeat(n));
    assert!(walk_on_large_stack(attribute).1);
}

/// A chain of calls or of indexes is outside the count of the guard:
/// `syn` parses it in a loop, and the reader walks a chain of 1.9 million
/// levels on its stack.
#[test]
fn a_long_chain_of_calls_or_indexes_parses_on_the_stack_of_the_reader() {
    // A unit of two tokens fits 990 000 times in the limit of tokens.
    // (`?` and `.` add to the count.)
    for (unit, n) in [("()", 1_900_000), ("[0]", 990_000)] {
        let text = format!(
            "fn f() {{ let _ = f{}; }}\nmod after {{}}\n",
            unit.repeat(n)
        );
        assert!(passes(&text), "{unit}");
        let (found, error) = walk_on_large_stack(text);
        assert!(!error, "{unit}");
        assert_eq!(found, 1, "{unit}");
    }
}

/// The number of items that the walk reads from its lists for one root
/// file of `n` nested inline modules, after its parse.
fn walk_reads(n: usize) -> usize {
    let text = format!("{}{}\n", "pub mod a { ".repeat(n), "}".repeat(n));
    ikarita_model::on_large_stack("test", crate::stack::STACK, move || {
        let files = BTreeSet::from(["src/lib.rs".to_owned()]);
        let mut sources = Sources::from_texts(&[("src/lib.rs", text.as_str())]);
        let mut walker = Walker::new(&files, &mut sources);
        READS.with(|reads| reads.set(0));
        let found = walker.target("src/lib.rs").len();
        assert_eq!(found, MODULE_DEPTH);
        READS.with(std::cell::Cell::get)
    })
    .expect("the thread starts")
}

#[test]
fn the_walk_of_nested_inline_modules_is_linear() {
    // Second audit, item 4: each level cost a copy of the path from the
    // file down to it, and each read of an item went down that path again.
    // Four times the levels must cost about four times the reads, not
    // sixteen times. A count of the work, not a time: the same on each
    // computer.
    let small = walk_reads(19_990 / 4);
    let large = walk_reads(19_990);
    assert!(
        large <= small * 5,
        "{small} reads for 4 997 levels, {large} reads for 19 990 levels"
    );
}

#[test]
fn a_file_that_a_limit_refuses_is_not_a_file_with_a_syntax_error() {
    // Second audit, item 3: the entry of a file that a limit refuses says
    // so; a file with a syntax error keeps its own entry.
    let files: BTreeSet<String> = ["src/lib.rs", "src/deep.rs", "src/large.rs", "src/broken.rs"]
        .iter()
        .map(|path| (*path).to_owned())
        .collect();
    let deep = format!("fn f() {{ let x = {}a; }}\n", "!".repeat(DEPTH + 1));
    let large = format!("fn f() {{}}\n{}", " ".repeat(crate::source::LIMIT));
    let mut sources = Sources::from_texts(&[
        ("src/lib.rs", "mod deep;\nmod large;\nmod broken;\n"),
        ("src/deep.rs", &deep),
        ("src/large.rs", &large),
        ("src/broken.rs", "fn f() { let = ; }\n"),
    ]);
    let mut walker = Walker::new(&files, &mut sources);
    walker.target("src/lib.rs");
    let errors: Vec<&str> = walker.syntax_errors.iter().map(String::as_str).collect();
    assert_eq!(errors, ["src/broken.rs"]);
    let refused: Vec<&str> = walker.refused.iter().map(String::as_str).collect();
    assert_eq!(refused, ["src/deep.rs", "src/large.rs"]);
}
