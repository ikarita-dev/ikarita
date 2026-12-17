use crate::parse::{JsFile, JsParser};

fn read(path: &str, source: &str) -> JsFile {
    JsParser::new().expect("grammars").read(path, source)
}

fn names(file: &JsFile) -> Vec<(&str, u32)> {
    file.variables
        .iter()
        .map(|v| (v.name.as_str(), v.line))
        .collect()
}

#[test]
fn each_form_that_counts_gives_its_name_and_line() {
    let source = r#"const a = process.env.STRIPE_SECRET_KEY;
const b = process.env["SENDGRID_API_KEY"];
const c = import.meta.env.VITE_POSTHOG_KEY;
const d = Bun.env.lower_case_ok;
const e = Deno.env.get("DENO_KEY");
const f = env.RESEND_API_KEY;
const g = c.env.DB_URL;
const h = this.env.API_TOKEN;
const { DATABASE_URL, REDIS_URL: redis } = process.env;
const { KV_NAME } = env;
"#;
    let file = read("src/a.ts", source);
    assert_eq!(
        names(&file),
        [
            ("STRIPE_SECRET_KEY", 1),
            ("SENDGRID_API_KEY", 2),
            ("VITE_POSTHOG_KEY", 3),
            ("lower_case_ok", 4),
            ("DENO_KEY", 5),
            ("RESEND_API_KEY", 6),
            ("DB_URL", 7),
            ("API_TOKEN", 8),
            ("DATABASE_URL", 9),
            ("REDIS_URL", 9),
            ("KV_NAME", 10),
        ]
    );
    assert_eq!(file.env_dynamic, None);
}

#[test]
fn each_form_that_does_not_count_gives_nothing() {
    let source = r#"const a = env.lower;
const b = config.env.Mixed;
const c = c.env.NAME_ok.more;
const d = process.envs.NAME;
const e = window.NAME;
const f = "process.env.IN_TEXT"; // process.env.IN_COMMENT
const { lower } = env;
"#;
    let file = read("src/a.js", source);
    assert!(names(&file).is_empty());
    assert_eq!(file.env_dynamic, None);
}

#[test]
fn a_name_that_is_not_a_fixed_text_gives_the_line_of_the_first_read() {
    let source = r#"const ok = process.env.FIRST;
const a = process.env[key];
const b = Deno.env.get(name);
const c = import.meta.env[`VITE_${x}`];
"#;
    let file = read("src/a.ts", source);
    assert_eq!(names(&file), [("FIRST", 1)]);
    assert_eq!(file.env_dynamic, Some(2));
}

#[test]
fn a_template_with_no_substitution_is_a_fixed_text() {
    let file = read("src/a.ts", "const a = process.env[`PLAIN`];\n");
    assert_eq!(names(&file), [("PLAIN", 1)]);
}
