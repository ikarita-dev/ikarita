//! The gate of the guard: a differential test against `syn`. Random
//! texts from units of the hostile forms and of a list of pieces of
//! expressions, types and patterns, with fixed seeds. Each text that
//! `syn` parses gives the real depth of its tree (the nested items,
//! statements, expressions, types, patterns and use trees); the largest
//! count of the
//! guard times `FACTOR` must be at least that depth.
//!
//! A postfix chain (`f()()`, `a[0][0]`, `a.f().g()`, `a?`, `a.b`,
//! `a.await`) is outside the claim: its receiver does not count as a
//! level, because `syn` parses the chain in a loop (`trailer_helper`) and
//! the reader holds a chain of 8 MiB (04b). Its arguments count.
//!
//! `FACTOR` is 4. See `guard::DEPTH` for the margin of the stack.

use std::str::FromStr;

use proc_macro2::TokenStream;
use syn::visit::{self, Visit};

use super::measure;
use super::tests::FORMS;

/// The factor between the depth of the tree and the count of the guard.
const FACTOR: usize = 4;

/// The depth of the tree of `syn`.
#[derive(Default)]
pub(super) struct Depth {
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
            fn visit_expr(&mut self, node: &'ast syn::Expr) {
                self.expression(node);
            }

            $(fn $method(&mut self, node: &'ast $node) {
                self.enter();
                visit::$method(self, node);
                self.now -= 1;
            })*
        }
    };
}

counted!(
    visit_type: syn::Type,
    visit_pat: syn::Pat,
    visit_item: syn::Item,
    visit_stmt: syn::Stmt,
    visit_use_tree: syn::UseTree,
    visit_impl_item: syn::ImplItem,
    visit_trait_item: syn::TraitItem,
    visit_foreign_item: syn::ForeignItem
);

impl Depth {
    /// An expression; the receiver of a postfix chain is at the level of
    /// the chain.
    fn expression(&mut self, node: &syn::Expr) {
        use syn::Expr;
        match node {
            Expr::Call(call) => {
                self.expression(&call.func);
                self.enter();
                call.args.iter().for_each(|arg| self.expression(arg));
                self.now -= 1;
            }
            Expr::MethodCall(call) => {
                self.expression(&call.receiver);
                self.enter();
                if let Some(turbofish) = &call.turbofish {
                    self.visit_angle_bracketed_generic_arguments(turbofish);
                }
                call.args.iter().for_each(|arg| self.expression(arg));
                self.now -= 1;
            }
            Expr::Index(index) => {
                self.expression(&index.expr);
                self.enter();
                self.expression(&index.index);
                self.now -= 1;
            }
            Expr::Field(field) => self.expression(&field.base),
            Expr::Try(try_expr) => self.expression(&try_expr.expr),
            Expr::Await(await_expr) => self.expression(&await_expr.base),
            _ => {
                self.enter();
                visit::visit_expr(self, node);
                self.now -= 1;
            }
        }
    }
}

/// The depth of the tree of the text, or `None` when `syn` refuses it.
pub(super) fn tree_depth(text: &str) -> Option<usize> {
    let file = syn::parse_file(text).ok()?;
    let mut depth = Depth::default();
    depth.visit_file(&file);
    Some(depth.most)
}

/// The largest count of the guard for the text.
pub(super) fn guard_count(text: &str) -> usize {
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

mod contexts;
mod pieces;

use contexts::CONTEXTS;

/// One random text: `n` units of one to three pieces of one context.
fn random_text(random: &mut Random) -> String {
    let context = &CONTEXTS[random.below(CONTEXTS.len())];
    // Half of the pieces lose the space after a punctuation, so that the
    // tokens of two pieces join (`|a,b|` and `|c|` give `|a,b||c|`).
    let pieces: Vec<(&str, &str)> = (0..1 + random.below(3))
        .map(|_| {
            let (open, close) = context.pieces[random.below(context.pieces.len())];
            let trimmed = open.trim_end();
            let joins = trimmed.ends_with(|c: char| c.is_ascii_punctuation());
            (
                if joins && random.below(2) == 0 {
                    trimmed
                } else {
                    open
                },
                close,
            )
        })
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
    println!("{parsed} texts parse");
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
