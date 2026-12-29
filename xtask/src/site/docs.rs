//! The pages of the Docs of the site (39a): six groups, and one page for
//! each question. Docs says each fact one time; the guide is short and
//! links to it.

/// A page of the Docs: its address, its title and what a person finds on
/// it.
pub struct Page {
    pub address: &'static str,
    pub title: &'static str,
    pub line: &'static str,
}

/// A group of pages: its title and its pages. A group is not in the
/// address of a page, so a page can change its group and keep its address.
pub type Group = (&'static str, &'static [Page]);

const fn page(address: &'static str, title: &'static str, line: &'static str) -> Page {
    Page {
        address,
        title,
        line,
    }
}

/// The groups in their order.
pub const GROUPS: [Group; 6] = [
    (
        "Set up",
        &[
            page(
                "/docs/install",
                "Install",
                "macOS and Linux, with a script, with cargo or from a binary",
            ),
            page(
                "/docs/first-map",
                "Your first map",
                "What it writes into your repository, and what to commit",
            ),
            page(
                "/docs/keep-it-current",
                "Keep it current",
                "The git hooks, the check and the CI job",
            ),
            page(
                "/docs/agents",
                "Your agent",
                "What it installs, what to ask it, and the rules that it reads",
            ),
            page(
                "/docs/update-and-remove",
                "Update and remove",
                "A new version for your team, and how to take it all away",
            ),
        ],
    ),
    (
        "The map",
        &[
            page(
                "/docs/boxes-and-lines",
                "Boxes and lines",
                "What each shape, line and number means",
            ),
            page(
                "/docs/cards-and-files",
                "Cards and files",
                "What a part does, and its code in the map",
            ),
            page(
                "/docs/descriptions",
                "Descriptions",
                "Who writes them, where they are, and how to add one",
            ),
            page(
                "/docs/changes",
                "What changed",
                "The marks, the reason of each commit, and what is different now",
            ),
            page(
                "/docs/impact",
                "Impact and addresses",
                "What can break, which URLs to check, and the way of one URL",
            ),
            page(
                "/docs/services-and-folders",
                "Services, jobs and folders",
                "Stripe, PostgreSQL, a cron, your content and your static files",
            ),
            page(
                "/docs/how-it-works",
                "How it works",
                "From the code to the map, with no build and no LLM",
            ),
        ],
    ),
    (
        "Your stack",
        &[
            page(
                "/docs/frameworks",
                "What each framework has",
                "One table for Laravel, CakePHP, Rails, Next.js, Axum and Go",
            ),
            page(
                "/docs/javascript",
                "TypeScript and JavaScript",
                "Next.js, Vue, Svelte, Astro and each other app",
            ),
            page(
                "/docs/ruby",
                "Ruby and Rails",
                "Rails, gems, Sinatra and Hanami",
            ),
            page(
                "/docs/php",
                "PHP",
                "Laravel, CakePHP, Symfony and plain PHP",
            ),
            page(
                "/docs/python",
                "Python",
                "Django, FastAPI, Flask, scripts and notebooks",
            ),
            page("/docs/rust", "Rust", "A Cargo workspace, and Axum"),
            page(
                "/docs/go",
                "Go",
                "Modules, and net/http, chi, Gin, Echo or gorilla/mux",
            ),
        ],
    ),
    (
        "Commands and settings",
        &[
            page(
                "/docs/commands",
                "Commands",
                "The help of each command, word for word",
            ),
            page(
                "/docs/settings",
                "Settings and files",
                "The variables, the exit codes, and each file that {{NAME}} writes",
            ),
            page(
                "/docs/json",
                "The map as JSON",
                "The parts and the relations as data",
            ),
        ],
    ),
    (
        "Sharing and privacy",
        &[
            page(
                "/docs/shared-links",
                "Shared links",
                "Make a link, open it, delete it",
            ),
            page(
                "/docs/pull-request-comment",
                "A comment in each pull request",
                "What changed and which URLs to check, for the person who reviews",
            ),
            page(
                "/docs/your-own-service",
                "Host your own service",
                "The share service on your own Cloudflare account",
            ),
            page(
                "/privacy",
                "Privacy",
                "What leaves your computer, and who can read it",
            ),
        ],
    ),
    (
        "When something is wrong",
        &[
            page(
                "/docs/not-on-the-map",
                "Missing routes or tables",
                "Why a route or a table is not on the map, and what to do",
            ),
            page(
                "/docs/problems",
                "Problems and repairs",
                "Find the line that you see, and what to do",
            ),
            page("/docs/limits", "Limits", "What the map does not show"),
        ],
    ),
];

/// The name of the file of a page of the Docs, or `None` for a page of
/// another part of the site, for example the privacy page.
fn file_name(address: &str) -> Option<&str> {
    address.strip_prefix("/docs/")
}

/// The names of the files of the pages, in the order of the menu. The
/// first page of the Docs is `index`.
pub fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once("index").chain(
        GROUPS
            .iter()
            .flat_map(|(_, pages)| pages.iter())
            .filter_map(|page| file_name(page.address)),
    )
}

/// The address of a page.
pub fn docs_address(name: &str) -> String {
    if name == "index" {
        "/docs/".to_owned()
    } else {
        format!("/docs/{name}")
    }
}

/// The words of the closed menu of a narrow window: where the reader is.
fn place(address: &str) -> String {
    GROUPS
        .iter()
        .flat_map(|(_, pages)| pages.iter())
        .find(|page| page.address == address)
        .map_or_else(
            || "Docs".to_owned(),
            |page| format!("Docs <span>{}</span>", page.title),
        )
}

/// The menu for the page `current`: a `details` element for a narrow
/// window and a `nav` for a wide one, with the same groups.
pub fn docs_menu(current: &str) -> String {
    let address = docs_address(current);
    let mut lists = String::new();
    for (title, pages) in &GROUPS {
        lists.push_str(&format!(
            "<p class=\"g-menu-title\">{title}</p>\n<ul class=\"g-pages\">\n"
        ));
        for page in *pages {
            let mark = if page.address == address {
                " aria-current=\"page\""
            } else {
                ""
            };
            lists.push_str(&format!(
                "<li><a href=\"{}\"{mark}>{}</a></li>\n",
                page.address, page.title
            ));
        }
        lists.push_str("</ul>\n");
    }
    format!(
        "<details class=\"g-menu-small\">\n<summary>{}</summary>\n{lists}</details>\n<nav class=\"g-menu g-menu-docs\" aria-label=\"Docs\">\n{lists}</nav>",
        place(&address)
    )
}

/// The groups on the first page of the Docs: each page with its line.
pub fn docs_groups() -> String {
    GROUPS
        .iter()
        .map(|(title, pages)| {
            let items: String = pages
                .iter()
                .map(|page| {
                    format!(
                        "<li><a href=\"{}\">{}</a><span>{}</span></li>\n",
                        page.address, page.title, page.line
                    )
                })
                .collect();
            format!(
                "<section class=\"d-group\">\n<h2>{title}</h2>\n<ul>\n{items}</ul>\n</section>\n"
            )
        })
        .collect::<String>()
        .trim_end()
        .to_owned()
}
