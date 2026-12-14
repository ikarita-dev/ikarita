use std::str::FromStr;

use super::*;

fn deep(text: &str) -> bool {
    too_deep(TokenStream::from_str(text).expect("the test text is a token stream"))
}

/// The text `before` + `unit` n times + `after` + `close` n times + `end`.
fn form(before: &str, unit: &str, after: &str, close: &str, end: &str, n: usize) -> String {
    format!("{before}{}{after}{}{end}", unit.repeat(n), close.repeat(n))
}

/// Each hostile form, with n nestings: (before, unit, after, close, end).
pub(crate) const FORMS: [(&str, &str, &str, &str, &str); 72] = [
    // The forms of the audit (finding 1).
    ("pub type T = ", "*const ", "u8;", "", ""),
    ("pub type T<'a> = ", "&'a ", "u8;", "", ""),
    ("pub type T = ", "fn()->", "u8;", "", ""),
    ("fn f() { let ", "a @ ", "_ = 1; }", "", ""),
    ("fn f() { let x = ", ".. ", "1; }", "", ""),
    ("fn f() { 'a: loop { ", "break 'a ", "1; } }", "", ""),
    // The forms that the first guard counted.
    ("fn f() ", "{", "", "}", ""),
    ("fn f() { let x = ", "(", "a", ")", "; }"),
    ("", "mod a {", "", "}", ""),
    ("pub type T = ", "Vec<", "u8", ">", ";"),
    ("pub type T = ", "& ", "u8;", "", ""),
    ("fn f() { let x = ", "!", "a; }", "", ""),
    ("fn f() { ", "return ", "a; }", "", ""),
    ("fn f() { let x = ", "|x| ", "a; }", "", ""),
    ("fn f() { ", "a = ", "a; }", "", ""),
    // Other forms.
    (
        "pub type T = Box<dyn Fn() -> ",
        "impl Fn() -> ",
        "u8>;",
        "",
        "",
    ),
    ("pub type T = ", "extern \"C\" fn()->", "u8;", "", ""),
    ("fn f() { ", "for x in ", "a {}", " {}", "}"),
    ("fn f() { ", "match ", "a {}", " {}", "}"),
    ("fn f() { ", "match x { _ => ", "1", " }", "}"),
    ("fn f() { ", "return a + ", "a; }", "", ""),
    ("fn f() { let x = ", "..a + ", "a; }", "", ""),
    ("fn f() { let x = ", "|x| a + ", "a; }", "", ""),
    ("fn f() { let x = ", "&raw const ", "a; }", "", ""),
    ("fn f() { let x = ", "#[a] - ", "1; }", "", ""),
    ("fn f() { let x = ", "-!-!-!-!a(", "1", ")", "; }"),
    ("pub type T = ", "A<<A as B>::C<", "u8", ">", ";"),
    ("pub type T = ", "A<<", "u8", " as B>::C>", ";"),
    ("fn f() { let x = ", "|a, b| ", "a; }", "", ""),
    // The forms of the review: a binary operator in a condition, and a
    // word after a generic bracket of `for<…>` or a prefix `?`.
    ("fn f() { let _ = ", "if a + ", "b", " {}", "; }"),
    ("fn f() { let _ = ", "match a + ", "b", " {}", "; }"),
    ("fn f() { let _ = ", "while a + ", "b", " {}", "; }"),
    ("fn f() { let _ = ", "if a* ", "b", " {}", "; }"),
    ("fn f() { let _ = ", "if a .. ", "b", " {}", "; }"),
    ("fn f() { let _ = ", "!if a + ", "b", " {}", "; }"),
    ("pub type T = ", "V<for<'a> fn() -> ", "u8", ">", ";"),
    ("pub type T = ", "V<for<> fn()->", "u8", ">", ";"),
    ("pub type T = ", "B<dyn for<> Fn()->", "u8", ">", ";"),
    ("pub type T = ", "V<impl for<'a> Fn() -> ", "u8", ">", ";"),
    ("pub type T = ", "V<dyn ?A + ", "u8", ">", ";"),
    // The forms of a search with a generator: a `<` that is a comparison,
    // closed by the `>` of a shift, and the binders of `unsafe<…>`.
    ("fn f() { ", "a < return a >> ", "a", "", " }"),
    ("fn f() { ", "a >> a < yield ", "a", "", " }"),
    ("fn f() { ", "while a >> a < ", "a", " {}", " }"),
    ("pub type T = ", "unsafe<'a> &'a ", "u8", "", ";"),
    // A `>>` that is a shift after a comparison: a prefix form follows.
    ("fn f() { let _ = ", "..a < b >> ", "a", "", "; }"),
    ("fn f() { let _ = ", "..=a < b >> ", "a", "", "; }"),
    ("fn f() { let _ = ", "|x| a < b >> ", "a", "", "; }"),
    ("fn f() { let _ = ", "|| a < b >> ", "a", "", "; }"),
    ("fn f() { let _ = ", "\"s\" + ..a < b >> ", "a", "", "; }"),
    // The proofs of the second review: a `|` that `syn` reads as an
    // operator, and a prefix before `->` or `@`.
    ("fn f() { x::<u8> | ", "return x::<u8> || ", "x", "", "; }"),
    (
        "fn f() { x as V<u8> | ",
        "return x as V<u8> || ",
        "x",
        "",
        "; }",
    ),
    ("fn f() { gen | ", "return gen || ", "x", "", "; }"),
    ("pub type T = ", "&&fn() -> ", "u8", "", ";"),
    ("fn f() { let ", "&&x @ ", "_", "", " = 1; }"),
    ("pub type T = ", "*const fn() -> ", "u8", "", ";"),
    // The proofs of the final review: closures with no space, whose `||`
    // ends the parameters of one closure and starts the next.
    ("pub fn f() { let _ = |a,b|", "|a,b|", " 0", "", "; }"),
    ("pub fn f() { let _ = |a| ", "|a,b|", "0", "", "; }"),
    ("pub fn f() { let _ = ", "|a: V<u8, u8>||b|", "0", "", "; }"),
    // The `=` of a joined `>=` or `>>=` ends a pattern with a leading `|`.
    ("fn f() { ", "if let | A::<u8>= |a, b| ", "0", " {}", " }"),
    (
        "fn f() { ",
        "while let | A::<u8>= |a, b| ",
        "0",
        " {}",
        " }",
    ),
    (
        "fn f() { ",
        "if let | A::<V<u8>>= |a, b| ",
        "0",
        " {}",
        " }",
    ),
    (
        "fn f() { ",
        "if true && let | A::<u8>= |a, b| ",
        "0",
        " {}",
        " }",
    ),
    ("fn f() { ", "if let | A::<u8>= !|a, b| ", "0", " {}", " }"),
    // A use tree: `syn` parses it by recursion (second audit, item 2).
    ("use ", "a::", "a;", "", ""),
    ("use ", "a::{", "a", "}", ";"),
    ("pub(crate) use ", "a::{b, ", "c", "}", ";"),
    ("fn f() { use ", "a::", "a; }", "", ""),
    // A `{}` group that does not end an item (second audit, item 3).
    ("const X: u8 = ", "|| || || {a} + ", "0;", "", ""),
    ("const X: u8 = ", "-----{a}.f(", "0", ")", ";"),
    (
        "impl ",
        "A<A<A<{1}, B<B<B<{2}, ",
        "u8",
        ">>>>>>",
        " for X {}",
    ),
    ("static X: V<u8>= ", "|| {a} + ", "0;", "", ""),
    ("impl A<{ ", "|| {a} + ", "0", "", " }> for X {}"),
];

/// The text of a form with n nestings.
pub(crate) fn hostile(at: usize, n: usize) -> String {
    let (before, unit, after, close, end) = FORMS[at];
    form(before, unit, after, close, end, n)
}

#[test]
fn real_code_passes() {
    let code = "fn f<T: Into<Vec<u8>>>(a: &mut Vec<Vec<u8>>) -> Result<(), Box<dyn std::error::Error>> {\n    let b = a.len() < 3 && a.len() >= 1 || !!true;\n    let c = |x: u8| x << 2 >> 1;\n    if b { a.push(vec![1 << 3]); } else if c(1) <= 2 { return Ok(()); }\n    match b { true => {} false => {} }\n    let _: HashMap<u8, Vec<Option<u8>>> = HashMap::new();\n    'outer: for x in 0..3 { break 'outer; }\n    let r = &raw const b;\n    Ok(())\n}\n";
    assert!(!deep(code));
    // Comparisons with `<` that stay open are counted only up to the end of
    // the statement.
    assert!(!deep(&"let x = a < b;\n".repeat(10_000)));
}

#[test]
fn long_flat_code_passes() {
    // `;` and `,` end the forms: no limit of length.
    let n = 2 * DEPTH;
    let statements = format!(
        "fn f() {{ {} }}",
        "for x in y { x(); } if a < b { c } 'l: loop { break 'l; } let v = |a, b| a + b;\n"
            .repeat(n)
    );
    let fields = format!("struct S {{ {} }}", "pub a: &'static [u8],\n".repeat(n));
    let args = format!("fn f() {{ g({}); }}", "a + b, x.y(1), ".repeat(n));
    // With no `;`, or with a `<` or a `|` that can stay open before `,`,
    // the forms add up: far more than real code needs.
    let n = DEPTH / 5;
    let items = "pub fn m(a: &[u8]) -> Option<u8> { a.get(0).copied() }\n".repeat(n);
    let arms = format!(
        "fn f(c: char) -> u8 {{ match c {{ {}_ => 0 }} }}",
        "'a'..='b' | 'c' => if a < b { 1 } else { 2 },\n".repeat(n / 2)
    );
    let calls = format!("fn f() {{ g({}); }}", "a < b, |x| x + 1, ".repeat(n / 2));
    let methods = format!(
        "impl S {{ {} }}",
        "#[inline] pub fn m(&self) -> Option<u8> { None }\n".repeat(n)
    );
    let else_ifs = format!(
        "fn f() {{ if a {{}}{} }}",
        " else if b == 1 { x = 1; }".repeat(n)
    );
    let patterns = format!(
        "fn f(c: char) -> bool {{ match c {{ {}'z' => true, _ => false }} }}",
        "'a'..='b' | ".repeat(n)
    );
    let chain = format!(
        "fn f() {{ let x = a{}; }}",
        " || !b && -c + *d".repeat(DEPTH / 15)
    );
    for text in [
        statements, fields, args, arms, calls, items, methods, else_ifs, patterns, chain,
    ] {
        assert!(!deep(&text), "{}", &text[..60]);
    }
}

#[test]
fn each_hostile_form_passes_the_limit() {
    for at in 0..FORMS.len() {
        let text = hostile(at, DEPTH);
        assert!(deep(&text), "{}", &text[..60.min(text.len())]);
    }
}

#[test]
fn each_hostile_form_under_the_limit_passes() {
    for at in 0..FORMS.len() {
        // The costliest form has 9 nestings in each unit.
        let text = hostile(at, DEPTH / 10);
        assert!(!deep(&text), "{}", &text[..60.min(text.len())]);
    }
}

#[test]
fn a_file_with_too_many_tokens_passes_the_limit() {
    assert!(!deep(&"x ".repeat(TOKENS)));
    assert!(deep(&"x ".repeat(TOKENS + 1)));
    // Each joined punctuation and each part of a lifetime counts.
    assert!(!deep(&"x::".repeat(TOKENS / 3)));
    assert!(deep(&"x::".repeat(TOKENS / 3 + 1)));
    assert!(!deep(&"'a ".repeat(TOKENS / 2)));
    assert!(deep(&"'a ".repeat(TOKENS / 2 + 1)));
}

#[test]
fn long_lists_of_patterns_and_closures_pass() {
    // A `|` after an operand and a closed closure leave no mark: the `,`
    // ends them (final review, defect 4).
    let n = 10_000;
    let texts = [
        format!("const X: [u8; {n}] = [{}];", "A | B, ".repeat(n)),
        format!(
            "fn f(x: u8) -> u8 {{ match x {{ {}_ => 0 }} }}",
            "A | B => 1,\n".repeat(n)
        ),
        format!(
            "fn f(x: u8) -> u8 {{ match x {{ {}_ => 0 }} }}",
            "| A | B => 1,\n".repeat(n)
        ),
        format!("fn f() {{ g({}); }}", "|x| x, ".repeat(n)),
        format!("fn f() {{ g({}); }}", "|a, b| a + b, ".repeat(n)),
        format!("fn f() {{ g({}); }}", "move || a, ".repeat(n)),
        format!("fn f() {{ let _ = [{}]; }}", "a || b, a |= b, ".repeat(n)),
    ];
    for text in texts {
        assert!(!deep(&text), "{}", &text[..60]);
    }
}

#[test]
fn a_long_use_path_passes_the_limit() {
    // `syn` parses a use tree by recursion: each `::` of a `use` item is
    // one level, also inside the `{}` groups of the item.
    let path = |n: usize| format!("use {}a;", "a::".repeat(n));
    assert!(deep(&path(DEPTH)));
    assert!(!deep(&path(DEPTH - 10)));
    let nested = format!("use a::{{b::{{c}}, {}e}};", "e::".repeat(DEPTH));
    assert!(deep(&nested));
    let pub_use = format!("pub(crate) use {}a;", "a::".repeat(DEPTH));
    assert!(deep(&pub_use));
    let in_body = format!("fn f() {{ use {}a; }}", "a::".repeat(DEPTH));
    assert!(deep(&in_body));
}

#[test]
fn paths_in_normal_code_and_many_use_items_pass() {
    // The `;` of each `use` item ends its count; a `::` outside a `use`
    // item adds nothing, also after `use<'a>` in a type.
    let n = DEPTH;
    let uses =
        "use std::collections::{HashMap, hash_map::Entry};\npub use a::b::c as d;\n".repeat(n);
    let paths = format!("fn f() {{ let _ = [{}]; }}", "a::b::c::d(), ".repeat(n));
    let precise = format!(
        "fn f<'a>() -> impl Sized + use<'a> {{ }}\n{}",
        "impl a::b::C for d::e::F {}\n".repeat(DEPTH / 10)
    );
    for text in [uses, paths, precise] {
        assert!(!deep(&text), "{}", &text[..60]);
    }
}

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
