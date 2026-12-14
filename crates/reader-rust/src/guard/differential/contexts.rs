//! The contexts of the random texts of the differential test: the text
//! around the pieces, and the pieces that go in it.

use super::pieces::{CHAINS, EXPR, ITEMS, JOINED, PAT, TYPE, USE};

/// The pieces of one context: the text around them, and each piece with
/// the text that closes it.
pub(super) struct Context {
    pub before: &'static str,
    pub after: &'static str,
    pub end: &'static str,
    pub pieces: &'static [(&'static str, &'static str)],
}

pub(super) const CONTEXTS: &[Context] = &[
    Context {
        before: "",
        after: "fn f() {}",
        end: "",
        pieces: ITEMS,
    },
    Context {
        before: "impl A { ",
        after: "fn f() {}",
        end: " }",
        pieces: ITEMS,
    },
    Context {
        before: "fn f() { ",
        after: "fn f() {}",
        end: " }",
        pieces: ITEMS,
    },
    Context {
        before: "const X: u8 = ",
        after: "a",
        end: ";",
        pieces: EXPR,
    },
    Context {
        before: "static X: V<u8>= ",
        after: "a",
        end: ";",
        pieces: JOINED,
    },
    Context {
        before: "fn f() { ",
        after: "0",
        end: " }",
        pieces: JOINED,
    },
    Context {
        before: "fn f() { let _ = ",
        after: "a",
        end: "; }",
        pieces: EXPR,
    },
    Context {
        before: "fn f() { ",
        after: "a",
        end: " }",
        pieces: EXPR,
    },
    Context {
        before: "pub type T = ",
        after: "u8",
        end: ";",
        pieces: TYPE,
    },
    Context {
        before: "pub type T = V<",
        after: "u8",
        end: ">;",
        pieces: TYPE,
    },
    Context {
        before: "fn f() { let ",
        after: "x",
        end: " = 1; }",
        pieces: PAT,
    },
    Context {
        before: "use ",
        after: "a",
        end: ";",
        pieces: USE,
    },
    Context {
        before: "fn f() { pub use ::",
        after: "a",
        end: "; }",
        pieces: USE,
    },
    Context {
        before: "fn f() { match 1 { ",
        after: "x",
        end: " => {} } }",
        pieces: PAT,
    },
    // The bodies of functions whose header has a type macro with braces
    // and then a container word (third audit).
    Context {
        before: "fn f() -> m!{} where impl A: B { ",
        after: "0",
        end: " }",
        pieces: CHAINS,
    },
    Context {
        before: "impl X { fn f() -> m!{} where impl A: B { ",
        after: "0",
        end: " } }",
        pieces: CHAINS,
    },
    Context {
        before: "trait T { fn f() where m!{}: A, impl B: C { ",
        after: "0",
        end: " } }",
        pieces: CHAINS,
    },
    Context {
        before: "impl m!{} for X where impl A: B { fn f() { ",
        after: "0",
        end: " } }",
        pieces: CHAINS,
    },
    Context {
        before: "enum E where m!{}: A, impl B: C { V = ",
        after: "0",
        end: " }",
        pieces: CHAINS,
    },
    Context {
        before: "fn f() -> ! { ",
        after: "0",
        end: " }",
        pieces: CHAINS,
    },
];
