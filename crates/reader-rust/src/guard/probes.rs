//! Probes that read files of the computer, run by hand: the false
//! refusals of the guard on real files, and the depth of the tree of `syn`
//! that overflows the stack of the reader.

use std::str::FromStr;

use proc_macro2::TokenStream;

use super::differential::{guard_count, tree_depth};
use super::measure;

/// The false refusals: each Rust file under `SCAN_FOLDER` (for example
/// `~/.cargo/registry/src`) that the guard refuses.
#[test]
#[ignore = "reads the files of a folder of the computer"]
fn the_guard_refuses_no_real_file() {
    let Some(root) = std::env::var_os("SCAN_FOLDER") else {
        return;
    };
    let mut folders = vec![std::path::PathBuf::from(root)];
    let (mut files, mut refused, mut largest) = (0, Vec::new(), Vec::new());
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && let Ok(text) = std::fs::read_to_string(&path)
                && let Ok(stream) = TokenStream::from_str(&text)
            {
                files += 1;
                let (count, over) = measure(stream.into_iter(), super::DEPTH);
                largest.push((count, path.display().to_string()));
                if over {
                    refused.push(format!("{count} {}", path.display()));
                }
            }
        }
    }
    println!("{files} files, {} refused", refused.len());
    largest.sort();
    for (count, path) in largest.iter().rev().take(10) {
        println!("LARGEST {count} {path}");
    }
    for line in &refused {
        println!("REFUSED {line}");
    }
}

/// The parse, the walk of the reader and a visit of the whole tree of the
/// file `PROBE_FILE`, on the stack of the reader and with no guard. A
/// stack overflow aborts the process: run it in a process of its own.
#[test]
#[ignore = "a probe of the stack, run by hand"]
fn the_stack_of_the_reader_holds_the_tree() {
    let Some(path) = std::env::var_os("PROBE_FILE") else {
        return;
    };
    let text = std::fs::read_to_string(path).expect("a text");
    let count = guard_count(&text);
    let depth = ikarita_model::on_large_stack("probe", crate::stack::STACK, move || {
        let file = syn::parse_file(&text).ok()?;
        let _code = crate::code::scope_code(&file.items, true, &crate::code::PathBudget::new());
        tree_depth(&text)
    })
    .expect("the thread starts");
    println!("PROBE count {count} depth {depth:?}");
}
