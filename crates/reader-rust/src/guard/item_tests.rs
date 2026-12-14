//! The tests of the ends of items (see `items`).

use super::DEPTH;
use super::differential::tree_depth;
use super::tests::deep;

#[test]
fn flat_items_do_not_add_up() {
    // Second audit, item 3: items that end with `}` at the level of the
    // file or in the body of an `impl`, a `trait`, a `mod` or an `extern`
    // block. `rustc` accepts each of these files.
    let n = 2 * DEPTH;
    let functions: String = (0..n)
        .map(|at| format!("pub fn f{at}(a: &u32) -> u32 {{ *a + {at} }}\n"))
        .collect();
    let methods = format!("impl S {{\n{functions}}}\n");
    let structs: String = (0..n)
        .map(|at| format!("pub struct S{at}<T> {{ pub a: Vec<T> }}\n"))
        .collect();
    let impls: String = (0..n)
        .map(|at| format!("impl From<T{at}> for U {{ fn from(_: T{at}) -> U {{ U }} }}\n"))
        .collect();
    let nested = format!(
        "pub mod a {{ pub trait T {{ }} {} }}\n",
        "impl A { }\n".repeat(n)
    );
    let foreign = format!("extern \"C\" {{ {} }}\n", "fn f() -> u32;\n".repeat(n));
    for text in [functions, methods, structs, impls, nested, foreign] {
        assert!(!deep(&text), "{}", &text[..60]);
    }
}

#[test]
fn a_group_that_does_not_end_an_item_keeps_its_count() {
    // The texts of the second audit that break simple rules: a closure
    // body goes on after a `{}` group, prefix operators stay open after
    // it, and a `{}` group in the header of an item does not end it.
    let n = DEPTH;
    let closures = format!("const X: u8 = {}0;\n", "|| || || {a} + ".repeat(n / 3));
    let prefixes = format!(
        "const X: u8 = {}0{};\n",
        "-----{a}.f(".repeat(n / 5),
        ")".repeat(n / 5)
    );
    let header = format!(
        "impl {}u8{} for X {{}}\n",
        "A<A<A<{1}, B<B<B<{2}, ".repeat(n / 4),
        ">>>>>>".repeat(n / 4)
    );
    // The `=` of a joined `>=` after the `>` that closes a `<`.
    let joined = format!("static X: V<u8>= {}0;\n", "|| || || {a} + ".repeat(n / 3));
    // A function body is a block: its items and its statements keep the
    // rules of a block.
    let blocks = format!(
        "fn f() {{ {}0{} }}\n",
        "-{a}.f(".repeat(n / 2),
        ")".repeat(n / 2)
    );
    for text in [closures, prefixes, header, joined, blocks] {
        assert!(deep(&text), "{}", &text[..60]);
    }
}

/// The bodies of the third audit: each piece is one more level of `syn`
/// inside the body of a function, and each `}` in it ends no item.
const CHAINS: [&str; 3] = ["|| {} + ", "break {} + ", "return {} + "];

/// Headers of a function, a method or a type whose header has a `{}`
/// group of a type macro and then a word `impl` (third audit): `syn`
/// reads the `{}` group as the body of the macro, not as the end of an
/// item, so the body after the header is a block. Each text is
/// (before, after): the body is `before` + the chain + `0` + `after`.
const HEADERS: [(&str, &str); 12] = [
    ("fn f() -> m!{} where impl A: B { ", " }"),
    ("impl X { fn f() -> m!{} where impl A: B { ", " } }"),
    ("fn f() where m!{}: A, impl B: C { ", " }"),
    ("impl X { fn f() where m!{}: A, impl B: C { ", " } }"),
    ("trait T { fn f() -> m!{} where impl A: B { ", " } }"),
    (
        "pub(crate) extern \"C\" fn f() -> m!{} where impl A: B { ",
        " }",
    ),
    ("fn f() -> a::m!{} where impl A: B { ", " }"),
    ("fn f() -> self::m!{} where impl A: B { ", " }"),
    ("fn f() -> Self!{} where impl A: B { ", " }"),
    ("fn f() -> gen!{} where impl A: B { ", " }"),
    ("enum E where m!{}: A, impl B: C { V = ", " }"),
    ("struct S where m!{}: A, impl B: C { a: [u8; 1] = ", " }"),
];

#[test]
fn a_type_macro_in_a_header_ends_no_item() {
    let mut passed = Vec::new();
    for (before, after) in HEADERS {
        for chain in CHAINS {
            // `syn` reads each header: the text is no syntax error.
            let small = format!("{before}{}0{after}\n", chain.repeat(3));
            assert!(tree_depth(&small).is_some(), "{small}");
            let text = format!("{before}{}0{after}\n", chain.repeat(DEPTH + 10_000));
            if !deep(&text) {
                passed.push(format!("{before}{chain}"));
            }
        }
    }
    assert!(passed.is_empty(), "under the limit: {passed:#?}");
}

#[test]
fn a_never_type_or_a_macro_item_keeps_flat_files_flat() {
    // The `!` after `->` is the never type: its `{}` is the body.
    let n = 2 * DEPTH;
    let never: String = (0..n)
        .map(|at| format!("pub fn f{at}() -> ! {{ loop {{}} }}\n"))
        .collect();
    let in_impl = format!("impl S {{\n{never}}}\n");
    // A macro call with braces at an item level is an item; its `{}`
    // group resets nothing, and nothing adds up after it.
    let macros = "m! { a } fn f() -> u8 { 1 }\n".repeat(n);
    let rules = "macro_rules! m { () => {} }\n".repeat(n);
    for text in [never, in_impl, macros, rules] {
        assert!(!deep(&text), "{}", &text[..60]);
    }
}

#[test]
fn a_header_with_a_type_macro_still_gets_its_body() {
    // A type macro in the header of an `impl` does not open the item
    // level; the body after it does.
    let n = 2 * DEPTH;
    let methods = "pub fn f(a: &u32) -> u32 { *a }\n".repeat(n);
    for header in ["impl m!{} ", "impl A for m!{} where m!{}: B "] {
        let text = format!("{header}{{\n{methods}}}\n");
        assert!(!deep(&text), "{}", &text[..60]);
    }
}
