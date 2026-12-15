use super::*;

fn code(text: &str) -> ScopeCode {
    let file = syn::parse_file(text).expect("the test text parses");
    scope_code(&file.items, true, &crate::code::PathBudget::new())
}

fn uses(code: &ScopeCode) -> Vec<(String, Option<String>, u32)> {
    code.uses
        .iter()
        .map(|used| (text(&used.path), used.alias.clone(), used.path.line))
        .collect()
}

fn text(path: &CodePath) -> String {
    let joined = path.segments.join("::");
    if path.leading_colon {
        format!("::{joined}")
    } else {
        joined
    }
}

fn paths(code: &ScopeCode) -> Vec<(String, u32)> {
    code.paths
        .iter()
        .map(|path| (text(path), path.line))
        .collect()
}

fn item(path: &str, alias: Option<&str>, line: u32) -> (String, Option<String>, u32) {
    (path.to_owned(), alias.map(str::to_owned), line)
}

#[test]
fn a_use_item_expands_into_paths_with_their_aliases() {
    let found = code(
        "use a::{b, c::d, self};\nuse a::b::*;\nuse a::b as c;\nuse x::y as _;\nuse ::g::h;\nuse k::{self as m};\nuse r#type::r#mod;\nuse p::{\n    q,\n    s::t,\n};\n",
    );
    assert_eq!(
        uses(&found),
        vec![
            item("a::b", Some("b"), 1),
            item("a::c::d", Some("d"), 1),
            item("a", Some("a"), 1),
            item("a::b", None, 2),
            item("a::b", Some("c"), 3),
            item("x::y", None, 4),
            item("::g::h", Some("h"), 5),
            item("k", Some("m"), 6),
            item("type::mod", Some("mod"), 7),
            item("p::q", Some("q"), 9),
            item("p::s::t", Some("t"), 10),
        ]
    );
    assert!(found.paths.is_empty());
}

#[test]
fn the_paths_of_each_place_of_the_code_with_two_names_or_a_leading_colon() {
    let found = code(
        "struct S { field: a::Money }\nimpl b::Trait for c::Type {}\nfn f<T: d::Bound>(x: Vec<e::Item>) -> f::Out {\n    let p = g::h::new();\n    match x { i::Kind::One => {} _ => {} }\n    j::price!(k::inside);\n    local;\n    ::l::m();\n    use n::o;\n}\n",
    );
    assert_eq!(
        paths(&found),
        vec![
            ("a::Money".to_owned(), 1),
            ("b::Trait".to_owned(), 2),
            ("c::Type".to_owned(), 2),
            ("d::Bound".to_owned(), 3),
            ("e::Item".to_owned(), 3),
            ("f::Out".to_owned(), 3),
            ("g::h::new".to_owned(), 4),
            ("i::Kind::One".to_owned(), 5),
            ("j::price".to_owned(), 6),
            ("::l::m".to_owned(), 8),
        ]
    );
    assert_eq!(uses(&found), vec![item("n::o", Some("o"), 9)]);
}

#[test]
fn no_path_inside_attributes_a_visibility_a_test_item_or_an_inline_module() {
    let found = code(
        "#[derive(serde::Serialize)]\n#[a::attribute]\npub(in crate::x) struct S;\n#[cfg(test)]\nmod tests { use a::b; }\n#[test]\nfn check() { a::b(); }\n#[cfg(all(test, unix))]\nuse c::d;\nmod inline { use e::f; }\nmod file;\nimpl S {\n    #[test]\n    fn inside() { g::h(); }\n}\nfn body() { mod local { use i::j; } }\n",
    );
    assert!(found.paths.is_empty(), "{:?}", paths(&found));
    assert!(found.uses.is_empty());
    // A module inside a function body is an inner scope with its own uses.
    assert_eq!(found.inner.len(), 1);
    assert_eq!(uses(&found.inner[0]), vec![item("i::j", Some("j"), 16)]);
}

#[test]
fn the_binding_calls_with_a_literal_or_with_another_argument() {
    let found = code(
        "fn f(env: Env) {\n    env.d1(\"DB\");\n    ctx.env.bucket(\n        \"FILES\",\n    );\n    env.kv(NAME);\n    env.queue(&format!(\"x\"));\n    env.durable_object(\"CARTS\");\n    env.d1(\"A\", 2);\n    env.secret(\"KEY\");\n}\n",
    );
    let calls: Vec<(StoreKind, Option<&str>, u32)> = found
        .bindings
        .iter()
        .map(|call| (call.kind, call.name.as_deref(), call.line))
        .collect();
    assert_eq!(
        calls,
        vec![
            (StoreKind::D1, Some("DB"), 2),
            (StoreKind::R2, Some("FILES"), 4),
            (StoreKind::Kv, None, 6),
            (StoreKind::Queue, None, 7),
            (StoreKind::DurableObject, Some("CARTS"), 8),
        ]
    );
}

#[test]
fn extern_crate_with_as_only_at_the_top_of_a_file() {
    let found = code("extern crate shop_core as core_old;\nextern crate log;\nfn f() {}\n");
    assert_eq!(
        found.externs,
        vec![("shop_core".to_owned(), "core_old".to_owned())]
    );
    let file = syn::parse_file("extern crate a as b;").expect("parses");
    assert!(
        scope_code(&file.items, false, &crate::code::PathBudget::new())
            .externs
            .is_empty()
    );
}

#[test]
fn the_same_path_in_the_same_scope_is_kept_one_time_with_its_lowest_line() {
    // A path resolves in the same way at each place of a scope, and the
    // facts keep the lowest line (04c), so the code keeps it one time: the
    // facts of a file of many copies of one path stay small (04b, "The
    // memory of the reader").
    let found = code(
        "use a::b;\nuse a::b;\nuse a::b as c;\nfn f() {\n    x::y;\n    ::x::y;\n    x::y;\n    a::b();\n}\nfn g() { x::y; mod m { use a::b; fn h() { x::y; } } }\n",
    );
    assert_eq!(
        uses(&found),
        [item("a::b", Some("b"), 1), item("a::b", Some("c"), 3)]
    );
    assert_eq!(
        paths(&found),
        [
            ("x::y".to_owned(), 5),
            ("::x::y".to_owned(), 6),
            ("a::b".to_owned(), 8)
        ]
    );
    // An inline module in a body is a scope of its own.
    let inner = &found.inner[0];
    assert_eq!(uses(inner), [item("a::b", Some("b"), 10)]);
    assert_eq!(paths(inner), [("x::y".to_owned(), 10)]);
}
