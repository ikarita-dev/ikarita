//! A template with a type before it: the file keeps each fact (19a, D1109).

use super::JsFile;
use super::tests::read;

fn exports(file: &JsFile) -> Vec<(&str, u32)> {
    let names = file.named.iter();
    names.map(|own| (own.name.as_str(), own.line)).collect()
}

/// The route of a health check, with a query that has a type.
const ROUTE: &str = r#"import { prisma } from "./db";

export async function GET() {
  const [row] = await prisma.$queryRaw<
    { ready: boolean; more: () => void }[]
  >`
    SELECT EXISTS (SELECT 1 FROM rooms) AS ready
  `;
  const key = process.env.HEALTH_KEY;
  return Response.json({ row, key });
}

export const POST = async () => fetch("https://api.example.com/ping");
"#;

#[test]
fn a_query_with_a_type_loses_no_fact() {
    for path in ["app/ready/route.ts", "app/ready/route.tsx"] {
        let file = read(path, ROUTE);
        assert!(!file.partial, "{path}");
        assert_eq!(exports(&file), [("GET", 3), ("POST", 13)]);
        let names: Vec<&str> = file.variables.iter().map(|own| own.name.as_str()).collect();
        assert_eq!(names, ["HEALTH_KEY"]);
        assert_eq!(file.addresses.len(), 1);
    }
}

/// The grammar takes the simple form for two comparisons, with no error: the
/// query has the same facts as the one with no type.
#[test]
fn a_simple_type_changes_nothing() {
    let of = |own: &str| {
        let text =
            format!("export const all = () => prisma.$queryRaw{own}`SELECT * FROM rooms`;\n");
        let file = read("a.ts", &text);
        assert!(!file.partial, "{own}");
        file
    };
    let plain = of("");
    assert_eq!(plain.open, [1]);
    for own in [
        "<Room>",
        "<Room[]>",
        "<Array<Room>>",
        "<Array<{ id: 1 }>>",
        "<A | B>",
    ] {
        assert_eq!(of(own), plain, "{own}");
    }
}

#[test]
fn a_text_that_looks_like_a_type_stays() {
    let source = "// a<b>`c`\nexport const text = \"a<b>`c`\";\nexport const more = `x<y>${\"`\"}`;\n\
        const n = a < b ? p.q<A[]>`x` : 1 > 2;\nimport(\"./<b>`\");\n";
    let file = read("a.ts", source);
    assert!(!file.partial);
    assert_eq!(exports(&file), [("text", 2), ("more", 3)]);
    assert_eq!(file.imports[0].name, "./<b>`");
    let view = "export const View = () => <p>a<b>`x`</b></p>;\n";
    assert!(!read("a.tsx", view).partial);
}

/// The last backtick of a template with HTML, and a comparison before a
/// template: no type.
#[test]
fn html_in_a_template_and_a_comparison_stay() {
    let source = "const size = max<3 ? 1 : 2;\nexport const icon = `<svg a=\"1\">`;\nexport const path = `<path d=\"${size}\">`;\n\
        export const more = size > `2`;\nexport const last = `${icon}${path}</svg>`;\n";
    for path in ["a.ts", "a.tsx"] {
        let file = read(path, source);
        assert!(!file.partial, "{path}");
        assert_eq!(exports(&file).len(), 4, "{path}");
    }
}

/// A statement that the parser cannot read keeps the names before the error.
#[test]
fn a_broken_body_keeps_the_name_of_its_function() {
    let source = "export async function GET() { return prisma.(x; }\n\n\
        export const POST = wrap(prisma.(x);\nexport const PUT = () => 1;\n";
    let file = read("app/api/route.ts", source);
    assert!(file.partial);
    assert_eq!(exports(&file)[0], ("GET", 1));
    let file = read(
        "a.ts",
        "export default async function handler() { return prisma.(x; }\n",
    );
    assert!(file.partial);
    assert_eq!(file.default_export, Some(1));
    // Nothing after the error is sure.
    let file = read("a.ts", "export const (a, GET = 1;\n");
    assert_eq!(exports(&file), []);
}
