//! Deep files on the large stack: the guard keeps each parse and walk
//! inside the stack, and a file over its limit never aborts the tool.

use super::*;
use crate::guard::tests::{FORMS, hostile};
use crate::guard::too_deep;
use crate::source::LIMIT;

/// Walks one root file on the large stack: the number of occurrences, and
/// true when the file counts as a file with a syntax error.
fn walk_on_large_stack(text: String) -> (usize, bool) {
    ikarita_model::on_large_stack("test", crate::stack::STACK, move || {
        let files = BTreeSet::from(["src/lib.rs".to_owned()]);
        let mut sources = Sources::from_texts(&[("src/lib.rs", text.as_str())]);
        let mut walker = Walker::new(&files, &mut sources);
        let found = walker.target("src/lib.rs").len();
        (found, !walker.syntax_errors.is_empty())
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
/// `syn` parses it in a loop, and the release build walks a chain of 1.9
/// million levels on the stack of the reader. A debug build has larger
/// frames.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "the release build only: cargo test --release"
)]
fn a_long_postfix_chain_parses_in_the_release_build() {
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
