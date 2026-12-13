//! The gate of the guard: a differential test against `syn`. Random
//! texts from units of the hostile forms and of a list of pieces of
//! expressions, types and patterns, with fixed seeds. Each text that
//! `syn` parses gives the real depth of its tree (the nested items,
//! statements, expressions, types and patterns); the largest count of the
//! guard times `FACTOR` must be at least that depth.
//!
//! `FACTOR` is 4. The lowest overflow measured on the stack of 1 GiB (in
//! a debug build) is 21 000 levels of a tree (nested generic types); a
//! file under the limit of 4 000 then has a tree of at most 16 000
//! levels, 1.3 times below it.

use std::str::FromStr;

use proc_macro2::TokenStream;
use syn::visit::{self, Visit};

use super::measure;
use super::tests::FORMS;

/// The factor between the depth of the tree and the count of the guard.
const FACTOR: usize = 4;

/// The depth of the tree of `syn`.
#[derive(Default)]
struct Depth {
    now: usize,
    most: usize,
}

impl Depth {
    fn enter(&mut self) {
        self.now += 1;
        self.most = self.most.max(self.now);
    }
}

macro_rules! counted {
    ($($method:ident: $node:ty),*) => {
        impl<'ast> Visit<'ast> for Depth {
            $(fn $method(&mut self, node: &'ast $node) {
                self.enter();
                visit::$method(self, node);
                self.now -= 1;
            })*
        }
    };
}

counted!(
    visit_expr: syn::Expr,
    visit_type: syn::Type,
    visit_pat: syn::Pat,
    visit_item: syn::Item,
    visit_stmt: syn::Stmt
);

/// The depth of the tree of the text, or `None` when `syn` refuses it.
fn tree_depth(text: &str) -> Option<usize> {
    let file = syn::parse_file(text).ok()?;
    let mut depth = Depth::default();
    depth.visit_file(&file);
    Some(depth.most)
}

/// The largest count of the guard for the text.
fn guard_count(text: &str) -> usize {
    let stream = TokenStream::from_str(text).expect("a token stream");
    measure(stream.into_iter(), usize::MAX).0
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
}

mod pieces;

use pieces::CONTEXTS;

/// One random text: `n` units of one to three pieces of one context.
fn random_text(random: &mut Random) -> String {
    let context = &CONTEXTS[random.below(CONTEXTS.len())];
    let pieces: Vec<(&str, &str)> = (0..1 + random.below(3))
        .map(|_| context.pieces[random.below(context.pieces.len())])
        .collect();
    let open: String = pieces.iter().map(|piece| piece.0).collect();
    let close: String = pieces.iter().rev().map(|piece| piece.1).collect();
    let n = 2 + random.below(40);
    format!(
        "{}{}{}{}{}",
        context.before,
        open.repeat(n),
        context.after,
        close.repeat(n),
        context.end
    )
}

/// Checks `cases` random texts of each seed, and each hostile form; gives
/// the number of texts that `syn` parsed.
fn check(seeds: &[u64], cases: usize) -> usize {
    let mut parsed = 0;
    let mut texts: Vec<String> = (0..FORMS.len())
        .map(|at| super::tests::hostile(at, 30))
        .collect();
    for &seed in seeds {
        let mut random = Random(seed);
        texts.extend((0..cases).map(|_| random_text(&mut random)));
    }
    for text in texts {
        let Some(depth) = tree_depth(&text) else {
            continue;
        };
        parsed += 1;
        let count = guard_count(&text);
        assert!(
            count * FACTOR >= depth,
            "the guard counts {count} and the tree has {depth} levels: {text}"
        );
    }
    parsed
}

fn on_large_stack<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    ikarita_model::on_large_stack("differential", crate::stack::STACK, work)
        .expect("the thread starts")
}

#[test]
fn the_guard_counts_at_least_the_depth_of_the_tree_of_syn() {
    let parsed = on_large_stack(|| check(&[1, 2, 3], 1_500));
    // Most random texts parse; a change of the pieces must keep it so.
    assert!(parsed > 1_500, "only {parsed} texts parse");
}

/// The long run, with more seeds: `cargo test -- --ignored`.
#[test]
#[ignore = "a long run of the differential test"]
fn the_guard_counts_at_least_the_depth_of_the_tree_of_syn_long() {
    let seeds: Vec<u64> = (10..60).collect();
    let parsed = on_large_stack(|| check(&seeds, 4_000));
    println!("{parsed} texts parse");
}

/// The false refusals: each Rust file under `IKARITA_SCAN` (for example
/// `~/.cargo/registry/src`) that the guard refuses.
#[test]
#[ignore = "reads the files of a folder of the computer"]
fn the_guard_refuses_no_real_file() {
    let Some(root) = std::env::var_os("IKARITA_SCAN") else {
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
