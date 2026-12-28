//! An `&` alone in the text of JSX: the component keeps each fact (19a, D1110).

use super::JsFile;
use super::tests::read;

/// The names of the variables that a file reads.
fn variables(file: &JsFile) -> Vec<&str> {
    file.variables.iter().map(|own| own.name.as_str()).collect()
}

/// A component with this body: it reads a variable and exports its name.
fn component(path: &str, body: &str) -> JsFile {
    let source = format!(
        "import {{ save }} from \"./save\";\nexport function Card() {{\n  const key = process.env.CARD_KEY;\n  {body}\n}}\n"
    );
    read(path, &source)
}

fn is_whole(file: &JsFile) -> bool {
    let named: Vec<&str> = file.named.iter().map(|own| own.name.as_str()).collect();
    !file.partial && named == ["Card"] && variables(file) == ["CARD_KEY"]
}

#[test]
fn an_and_in_jsx_text_loses_no_fact() {
    for path in ["a.tsx", "a.jsx", "a.js"] {
        for body in [
            "return <button onClick={save}>Save & Close</button>;",
            "return <>Q&A</>;",
            "return <p>\n    Files & <b>Folders</b> &\n    more &amp; &nbsp;&#38; {key} & end\n  </p>;",
            "return save(<p>A & B</p>, <p>é & ü</p>);",
        ] {
            assert!(is_whole(&component(path, body)), "{path}: {body}");
        }
    }
}

/// Code, a string and an attribute beside the text keep their `&`: the facts
/// come from the text of the file.
#[test]
fn an_and_that_is_no_jsx_text_stays() {
    let body = "const mask = save & 1; type Both = A & B;\n  \
        fetch(\"https://api.example.com/x?a=1&b=2\");\n  \
        return mask && <a title=\"A & B\" href={`/x?a=1&b=2`}>Terms & Rules</a>;";
    let file = component("a.tsx", body);
    assert!(is_whole(&file));
    assert_eq!(file.addresses.len(), 1);
    // With no error, the text is not parsed a second time: code stays code.
    assert!(!read("a.tsx", "const a = b & c;\nconst d = <p>x &amp; y</p>;\n").partial);
    // An error in code that has an `&` is still one.
    assert!(read("a.tsx", "export const a = (b & ;\n").partial);
    assert!(read("a.tsx", "export const a = <p>x & y;\n").partial);
}

/// Both forms in one file, also in one statement.
#[test]
fn a_typed_query_and_an_and_in_one_component() {
    let body = "const rows = await prisma.$queryRaw<{ id: string }[]>`SELECT 1`;\n  \
        const more = sql<number>`count(*)`;\n  return <p title=\"a<b>\">{rows} & {more & 1}</p>;";
    let source = format!(
        "export async function Card() {{\n  const key = process.env.CARD_KEY;\n  {body}\n}}\n"
    );
    let file = read("app/page.tsx", &source);
    assert!(is_whole(&file));
}
