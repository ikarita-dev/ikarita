//! The proposed part of the template view (23a, D351), in the snapshot:
//! a barrel is left out, the part that the most parts use comes first, a
//! tie goes to the first stable name, and with each part described there
//! is no part.

use super::harness::TestRepo;

/// The value of `proposed` in the snapshot of `open --out`.
fn proposed(files: &[(&str, &str)]) -> String {
    let repo = TestRepo::new();
    repo.write("package.json", "{ \"name\": \"web\" }\n");
    for (path, text) in files {
        repo.write(path, text);
    }
    repo.commit_all();
    let ran = repo.run(&["open", "--out", "page.html"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let page = repo.read("page.html");
    let at = page.find("\"proposed\":").expect("the field") + "\"proposed\":".len();
    page[at..]
        .split([',', '}'])
        .next()
        .expect("a value")
        .to_owned()
}

#[test]
fn a_barrel_is_left_out_and_the_most_used_part_comes_first() {
    let found = proposed(&[
        (
            "src/index.ts",
            "// All of it.\nexport * from \"./a\";\nexport { b } from \"./b\";\n",
        ),
        ("src/a.ts", "export const a = 1;\n"),
        (
            "src/b.ts",
            "import { a } from \"./a\";\nexport const b = a;\n",
        ),
        (
            "src/c.ts",
            "import { a } from \"./a\";\nimport { b } from \"./b\";\nexport const c = a + b;\n",
        ),
    ]);
    assert!(found.ends_with("src/a.ts\""), "{found}");
}

#[test]
fn a_tie_goes_to_the_first_stable_name() {
    let found = proposed(&[
        (
            "src/main.ts",
            "import { x } from \"./x\";\nimport { y } from \"./y\";\nconsole.log(x + y);\n",
        ),
        ("src/y.ts", "export const y = 1;\n"),
        ("src/x.ts", "export const x = 1;\n"),
    ]);
    assert!(found.ends_with("src/x.ts\""), "{found}");
}

#[test]
fn with_each_part_described_there_is_no_part() {
    let found = proposed(&[
        (
            "src/index.ts",
            "/** The start of the web app. */\nimport { x } from \"./x\";\nconsole.log(x);\n",
        ),
        ("src/x.ts", "/** The value x. */\n\nexport const x = 1;\n"),
    ]);
    assert_eq!(found, "null");
}
