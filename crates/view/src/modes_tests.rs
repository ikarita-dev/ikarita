//! The three deliveries of the view (D335): each holds only the script
//! files that it can run, and no code that it holds names a function or a
//! constant of a file that it does not hold. The size of the style and the
//! script of each delivery (12g, D336).

use std::fs;
use std::path::Path;

use super::{Mode, local_page, script, script_files, service};

/// The version of this build: the size test measures the real text.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The address of a share service, for a page of the mode `local`.
const SERVICE: &str = "https://share.example";

fn read(path: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("files")
            .join(path),
    )
    .expect("a view file")
}

/// The lines of a script text without the lines of a comment.
fn code_lines(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The names that a script file defines at its top level.
fn defined(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            ["async function ", "function ", "const ", "let ", "class "]
                .iter()
                .find_map(|start| line.strip_prefix(start))
        })
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
                .collect()
        })
        .collect()
}

/// True when `code` has `name` as a whole word.
fn names(code: &str, name: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    code.match_indices(name).any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + name.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

#[test]
fn each_left_out_file_is_a_script_file() {
    let all = script_files();
    for mode in Mode::ALL {
        for path in mode.left_out() {
            assert!(all.contains(path), "{mode:?} leaves out {path}");
        }
    }
}

#[test]
fn the_later_code_is_a_list_of_script_files_and_no_part_that_only_one_page_has() {
    let all = script_files();
    for path in crate::later::FILES {
        assert!(all.contains(path), "{path}");
        assert!(!Mode::ALL.iter().any(|mode| mode.left_out().contains(path)));
    }
}

#[test]
fn no_mode_names_a_function_or_a_constant_that_it_does_not_hold() {
    for mode in Mode::ALL {
        let held: Vec<&str> = script_files()
            .into_iter()
            .filter(|path| !mode.left_out().contains(path))
            .collect();
        let held_names: Vec<String> = held.iter().flat_map(|path| defined(&read(path))).collect();
        let code = code_lines(&script(VERSION, mode));
        for path in mode.left_out() {
            for name in defined(&read(path)) {
                if held_names.contains(&name) {
                    continue;
                }
                assert!(
                    !names(&code, &name),
                    "the mode {mode:?} names {name} of {path}, which it does not hold"
                );
            }
        }
        // The start and the button of each page are there one time.
        for start in ["function startPage(", "function startShare("] {
            assert_eq!(code.matches(start).count(), 1, "{mode:?}: {start}");
        }
    }
}

#[test]
fn each_page_holds_the_code_of_its_button_share() {
    // The button `Share` of a local page, and the copy of the other pages.
    let send = "'Delete link'";
    let copy = "' Each person who can open this page opens it at this position.'";
    let local = local_page(VERSION, "{}", Some(SERVICE), None);
    assert!(local.contains(send) && !local.contains(copy));
    let file = local_page(VERSION, "{}", None, None);
    assert!(file.contains(copy) && !file.contains(send));
    assert!(!file.contains("function unlock(") && !file.contains("function throughStream("));
    let shared = script(VERSION, Mode::Shared);
    assert!(shared.contains(copy) && !shared.contains(send));
    assert!(shared.contains("function unlock(") && shared.contains("async function startPage("));
    // The live map of the site has the view of the service with a data
    // block (16a): the view of the service also starts from a data block.
    assert!(shared.contains("function startData("));
}

/// The bytes of the inline script and style blocks of a local page,
/// without the data block, as the browser test counts them, also the later
/// code.
fn inline_code(page: &str) -> usize {
    let mut bytes = 0;
    for (open, close) in [
        ("<script>", "</script>"),
        (crate::later::BLOCK, "</script>"),
        ("<style>", "</style>"),
    ] {
        for (at, _) in page.match_indices(open) {
            let start = at + open.len();
            bytes += page[start..].find(close).expect("the end of a block");
        }
    }
    bytes
}

/// 12g, "The size and the speed" (D336): the style and the script of each
/// of the three deliveries, with no minification, and the largest is at
/// most 224 000 bytes. The local pages count their inline blocks: the
/// script of the ground, the style and the script; the view of the
/// service counts its files `ground.js`, `view.css` and `view.js`.
#[test]
fn the_style_and_the_script_of_each_delivery_are_at_most_224_000_bytes() {
    let local = inline_code(&local_page(VERSION, "{}", Some(SERVICE), None));
    let file = inline_code(&local_page(VERSION, "{}", None, None));
    let [_, ground, style, view, ..] = service::files(VERSION);
    let shared = ground.1.len() + style.1.len() + view.1.len();
    let key = "0".repeat(64);
    let served = inline_code(&crate::served_page(VERSION, "{}", SERVICE, &key, None).0);
    println!(
        "style and script: served {served}, local {local}, file {file}, shared {shared} bytes"
    );
    for (delivery, bytes) in [
        ("served", served),
        ("local", local),
        ("file", file),
        ("shared", shared),
    ] {
        assert!(
            bytes <= 224_000,
            "the style and the script of the page of the mode {delivery} have {bytes} bytes"
        );
    }
}
