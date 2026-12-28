//! The pages and routes of one App (22c, "The tests").

use std::collections::{BTreeSet, HashMap};

use ikarita_model::Listed;

use super::{framework, page_label};
use crate::child::Read;
use crate::parse::JsParser;

/// The labels of the items of an App, with the path of each file, and the
/// paths of the entries.
fn items(word: &str, files: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let mut parser = JsParser::new().expect("the grammars");
    let mut reads = HashMap::new();
    let mut kept = BTreeSet::new();
    for (path, source) in files {
        if crate::paths::is_source(path) && !path.contains(".test.") {
            kept.insert((*path).to_owned());
            let file = parser.read(path, source);
            reads.insert(
                (*path).to_owned(),
                Read::File {
                    generated: false,
                    file: Box::new(file),
                },
            );
        }
    }
    let paths: Vec<&str> = files.iter().map(|(path, _)| *path).collect();
    let folders: BTreeSet<String> = paths
        .iter()
        .flat_map(|path| {
            let mut list = Vec::new();
            let mut folder = *path;
            while let Some((up, _)) = folder.rsplit_once('/') {
                list.push(up.to_owned());
                folder = up;
            }
            list
        })
        .collect();
    let pages = (word == "Nuxt app").then(|| "pages".to_owned());
    let found = framework(
        word,
        ".",
        pages,
        &paths,
        &kept,
        &|f| folders.contains(f),
        &reads,
    );
    let labels = found
        .items
        .iter()
        .map(|(path, item)| match item {
            Listed::Page(page) => format!("{} {path}", page.label),
            Listed::Entry(entry) => {
                format!("{} {path}:{}", entry.label, entry.place.line.unwrap_or(0))
            }
        })
        .collect();
    let entries = found
        .entries
        .iter()
        .filter_map(|e| e.place.as_ref().map(|p| p.path.clone()))
        .collect();
    (labels, entries)
}

#[test]
fn next_with_both_routers_and_each_special_file() {
    let (labels, entries) = items(
        "Next.js app",
        &[
            ("src/app/page.tsx", "export default function Page() {}\n"),
            ("src/app/layout.tsx", "export default function L() {}\n"),
            ("src/app/sitemap.ts", "export default function S() {}\n"),
            (
                "src/app/api/orders/route.ts",
                "export async function GET() {}\nexport async function POST() {}\n",
            ),
            ("src/app/api/broken/route.ts", "export * from \"./x\";\n"),
            ("src/app/api/x/page.test.tsx", "export default 1;\n"),
            (
                "pages/api/hello.ts",
                "export default function handler() {}\n",
            ),
            ("pages/about.mdx", "# About\n"),
        ],
    );
    assert_eq!(
        labels,
        [
            "/ src/app/page.tsx",
            "GET /api/orders src/app/api/orders/route.ts:1",
            "POST /api/orders src/app/api/orders/route.ts:2",
            "ANY /api/hello pages/api/hello.ts:1",
            "/about pages/about.mdx",
        ]
    );
    assert_eq!(entries, ["src/app/api/broken/route.ts"]);
}

#[test]
fn astro_and_sveltekit() {
    let (labels, _) = items(
        "Astro website",
        &[
            ("src/pages/index.astro", ""),
            ("src/pages/about.html", "<!doctype html>"),
            ("src/pages/feed.xml.ts", "export const GET = () => {};\n"),
            (
                "src/pages/api/search.ts",
                "export async function get() {}\nexport function del() {}\n",
            ),
            ("src/pages/_draft.astro", ""),
        ],
    );
    assert_eq!(
        labels,
        [
            "/ src/pages/index.astro",
            "/about src/pages/about.html",
            "GET /feed.xml src/pages/feed.xml.ts:1",
            "DELETE /api/search src/pages/api/search.ts:2",
            "GET /api/search src/pages/api/search.ts:1",
        ]
    );
    let (labels, _) = items(
        "SvelteKit app",
        &[
            ("src/routes/+layout.svelte", ""),
            (
                "src/routes/api/items/+server.ts",
                "export function GET() {}\nexport function POST() {}\nexport function fallback() {}\n",
            ),
        ],
    );
    assert_eq!(
        labels,
        [
            "ANY /api/items src/routes/api/items/+server.ts:3",
            "GET /api/items src/routes/api/items/+server.ts:1",
            "POST /api/items src/routes/api/items/+server.ts:2",
        ]
    );
}

#[test]
fn another_app_gives_nothing() {
    assert_eq!(
        items(
            "Vite website",
            &[("src/pages/a.ts", "export const GET = 1;\n")]
        )
        .0
        .len(),
        0
    );
}

/// 22c, "A static file" (D333): a page in the static folder of its
/// framework has the path that the website serves; another page keeps its
/// path from the App folder.
#[test]
fn a_static_page_has_the_path_that_the_website_serves() {
    for word in [
        "Next.js app",
        "Astro website",
        "Nuxt app",
        "React Router app",
        "Vite website",
    ] {
        assert_eq!(
            page_label(word, "public/help/forms/contact.html"),
            "/help/forms/contact.html"
        );
        assert_eq!(page_label(word, "static/faq.html"), "static/faq.html");
    }
    assert_eq!(
        page_label("SvelteKit app", "static/help/faq.html"),
        "/help/faq.html"
    );
    assert_eq!(
        page_label("SvelteKit app", "public/faq.html"),
        "public/faq.html"
    );
    // A file in a folder whose name only starts with the name.
    assert_eq!(
        page_label("Next.js app", "publications/a.html"),
        "publications/a.html"
    );
    // Another word, or a page outside the folder.
    assert_eq!(page_label("website", "public/a.html"), "public/a.html");
    assert_eq!(
        page_label("Vite website", "app/index.html"),
        "app/index.html"
    );
}

/// Next.js reads a route file with each of its four extensions. A route
/// with a body that the parser cannot read is still a route.
#[test]
fn each_route_file_of_next_has_its_url() {
    let get = "export const GET = () => new Response(<p>x</p>);\n";
    let broken = "export async function GET() {\n  return prisma.(x;\n}\n";
    let (labels, entries) = items(
        "Next.js app",
        &[
            ("app/a/route.jsx", get),
            ("app/b/route.tsx", get),
            ("app/c/route.ts", broken),
        ],
    );
    assert_eq!(
        labels,
        [
            "GET /a app/a/route.jsx:1",
            "GET /b app/b/route.tsx:1",
            "GET /c app/c/route.ts:1"
        ]
    );
    assert_eq!(entries, Vec::<String>::new());
}
