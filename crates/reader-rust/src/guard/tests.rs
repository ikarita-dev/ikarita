use std::str::FromStr;

use super::*;

fn deep(text: &str) -> bool {
    too_deep(TokenStream::from_str(text).expect("the test text is a token stream"))
}

#[test]
fn real_code_passes() {
    let code = "fn f<T: Into<Vec<u8>>>(a: &mut Vec<Vec<u8>>) -> Result<(), Box<dyn std::error::Error>> {\n    let b = a.len() < 3 && a.len() >= 1 || !!true;\n    let c = |x: u8| x << 2 >> 1;\n    if b { a.push(vec![1 << 3]); } else if c(1) <= 2 { return Ok(()); }\n    match b { true => {} false => {} }\n    let _: HashMap<u8, Vec<Option<u8>>> = HashMap::new();\n    Ok(())\n}\n";
    assert!(!deep(code));
    // Comparisons with `<` that stay open are counted only up to the end of
    // the statement.
    assert!(!deep(&"let x = a < b;\n".repeat(10_000)));
}

#[test]
fn each_hostile_form_passes_a_limit() {
    let forms = [
        format!("fn f() {}{}", "{".repeat(DEPTH), "}".repeat(DEPTH)),
        format!(
            "fn f() {{ let x = {}a{}; }}",
            "(".repeat(DEPTH),
            ")".repeat(DEPTH)
        ),
        format!("{}{}", "mod a {".repeat(DEPTH), "}".repeat(DEPTH)),
        format!("type T = {}u8{};", "Vec<".repeat(DEPTH), ">".repeat(DEPTH)),
        format!("type T = {}u8;", "&".repeat(RUN + 1)),
        format!("fn f() {{ let x = {}a; }}", "!".repeat(RUN + 1)),
        format!("fn f() {{ let x = {}a; }}", "- ".repeat(RUN + 1)),
        format!("fn f() {{ {}a; }}", "return ".repeat(RUN + 1)),
        format!("fn f() {{ let x = {}a; }}", "|x| ".repeat(SEGMENT)),
        format!("fn f() {{ {}a; }}", "a = ".repeat(SEGMENT + 1)),
        format!("fn f() {{ {}a; }}", "a += ".repeat(SEGMENT + 1)),
    ];
    for form in &forms {
        assert!(deep(form), "{}", &form[..40.min(form.len())]);
    }
}

#[test]
fn just_under_each_limit_passes() {
    let half = DEPTH / 2;
    let forms = [
        format!("fn f() {}{}", "{".repeat(half), "}".repeat(half)),
        format!("type T = {}u8{};", "Vec<".repeat(half), ">".repeat(half)),
        format!("fn f() {{ let x = {}a; }}", "!".repeat(RUN)),
        format!("fn f() {{ {}a; }}", "a = ".repeat(SEGMENT - 1)),
    ];
    for form in &forms {
        assert!(!deep(form), "{}", &form[..40.min(form.len())]);
    }
}
