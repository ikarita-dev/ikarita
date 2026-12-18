use crate::code::{PathBudget, ScopeCode, scope_code};

fn code(text: &str) -> ScopeCode {
    let file = syn::parse_file(text).expect("the test text parses");
    scope_code(&file.items, true, &PathBudget::new())
}

fn reads(code: &ScopeCode) -> Vec<(Option<&str>, u32, bool)> {
    code.variables
        .iter()
        .map(|read| (read.name.as_deref(), read.line, read.method))
        .collect()
}

#[test]
fn each_form_that_counts_gives_its_name_and_line() {
    let found = code(
        r#"fn f(env: &Env) {
    let a = std::env::var("A");
    let b = env::var_os("B");
    let c = dotenvy::var("C");
    let d = env!("D");
    let e = option_env!("E", "the message");
    let f = env.secret("F");
    let g = env.var("G");
}
"#,
    );
    assert_eq!(
        reads(&found),
        [
            (Some("A"), 2, false),
            (Some("B"), 3, false),
            (Some("C"), 4, false),
            (Some("D"), 5, false),
            (Some("E"), 6, false),
            (Some("F"), 7, true),
            (Some("G"), 8, true),
        ]
    );
}

#[test]
fn a_name_that_is_not_a_literal_and_the_forms_that_do_not_count() {
    let found = code(
        r#"const TOKEN_ENV: &str = "T";
fn f(env: &Env, name: &str) {
    let a = std::env::var(TOKEN_ENV);
    let b = var("X");
    let c = other::var("Y");
    let d = env.secret(name);
    let e = env.vars("Z");
}
"#,
    );
    assert_eq!(reads(&found), [(None, 3, false)]);
}
