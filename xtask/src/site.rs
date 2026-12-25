//! The files of the site of the share service (D180, 14e "The pages of
//! the service"): `cargo xtask view` writes them into
//! `share-service/assets/site/` from the sources in
//! `share-service/site/`.
//!
//! - Each page gets the parts `{{HEAD}}`, `{{BAR}}` and `{{FOOT}}` of
//!   `parts/`, the licence line of the site, and `{{NAME}}` and
//!   `{{VERSION}}` (and `{{NAME_UPPER}}`, for a variable of the
//!   environment). Only the tokens of the service stay: `{{DATE}}` (the
//!   page `stopped`) and `{{REPORT}}` (the privacy page).
//! - `{{PLATFORMS}}` is the part `platforms.html`: where the program runs
//!   (D202), the same on the home page and on the page `Start`.
//! - `{{PROMPT}}` is the part `prompt.html`: the line to paste into an
//!   agent (D691), the same on the home page and in the guide.
//! - Each page of the guide also gets its menu (`{{GUIDE_MENU}}`) and the
//!   link to the next page (`{{GUIDE_NEXT}}`), from `GUIDE`.
//! - `site.css` is the style files of `css/` in the order of `STYLES`;
//!   `site.js` is the licence comment and `site.js`.
//! - The fonts with their licence texts, the pictures and the icon are
//!   copied as they are.
//! - `install.sh`, `llms.txt` (30a), `setup.md` (30b) and `robots.txt` get
//!   `{{NAME}}`, `{{NAME_UPPER}}` and `{{VERSION}}`: the install script
//!   installs the version of the site by default (D531).
//! - `sitemap.xml` has the address of each page that a search engine may
//!   read: the home page, the privacy page and the guide (D696).
//! - `example.html` and `example-rails.html` are the view of this version
//!   with the snapshot of a bike workshop in its data block
//!   (`example/next.json`, `example/rails.json`), for the live map of the
//!   home page.

use std::fs;
use std::path::Path;

use ikarita_model::NAME;
use ikarita_view::{data_block, named, service};

use crate::error::Error;

/// The folder of the sources of the site, from the root.
pub const SITE: &str = "share-service/site";

/// The pages that are not in the guide.
const PAGES: [&str; 6] = [
    "home.html",
    "privacy.html",
    "not-found.html",
    "no-page.html",
    "stopped.html",
    "service-error.html",
];

/// The pages of the guide in their order: the name of the file and of the
/// address (`/guide/<name>`; the first is `/guide/`), and the title.
pub const GUIDE: [(&str, &str); 7] = [
    ("start", "Start"),
    ("read-the-map", "Read the map"),
    ("see-a-change", "See a change"),
    ("keep-it-current", "Keep it current"),
    ("share-with-your-team", "Share with your team"),
    ("use-it-with-your-agent", "Use it with your agent"),
    ("commands", "Commands"),
];

/// The style files of `css/`, joined in this order into `site.css`.
const STYLES: [&str; 9] = [
    "tokens",
    "base",
    "chrome",
    "home",
    "share",
    "agent",
    "page",
    "guide",
    "platforms",
];

/// The folders whose files are copied as they are.
const COPIED_FOLDERS: [&str; 2] = ["fonts", "img"];

/// The files that are copied as they are.
const COPIED_FILES: [&str; 1] = ["icon.svg"];

/// The texts with the tokens of the name and the version (30a, 30b).
const TEXTS: [&str; 4] = ["install.sh", "llms.txt", "robots.txt", "setup.md"];

/// The live maps of the home page: the page, its snapshot and the name of
/// the framework.
const EXAMPLES: [(&str, &str, &str); 2] = [
    ("example.html", "example/next.json", "Next.js"),
    ("example-rails.html", "example/rails.json", "Rails"),
];

fn read(path: &Path) -> Result<Vec<u8>, Error> {
    fs::read(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })
}

fn source_text(root: &Path, name: &str) -> Result<String, Error> {
    Ok(String::from_utf8_lossy(&read(&root.join(SITE).join(name))?).into_owned())
}

/// The licence line of each page of the site.
#[must_use]
pub fn licence_line(version: &str) -> String {
    format!(
        "<!-- {NAME} {version} (https://github.com/{NAME}-dev/{NAME}): the site of {NAME}. Its text, its script and its style have the licence MIT OR Apache-2.0; its two fonts have the licence OFL-1.1 (/site/fonts/). -->"
    )
}

/// The address of a page of the guide.
fn guide_address(name: &str) -> String {
    if name == GUIDE[0].0 {
        "/guide/".to_owned()
    } else {
        format!("/guide/{name}")
    }
}

/// The menu of the guide for the page `current`: a `details` element for
/// a narrow window and a `nav` for a wide one, with the same list.
fn guide_menu(current: usize) -> String {
    let items: String = GUIDE
        .iter()
        .enumerate()
        .map(|(at, (name, title))| {
            let mark = if at == current {
                " aria-current=\"page\""
            } else {
                ""
            };
            format!(
                "<li><a href=\"{}\"{mark}>{title}</a></li>\n",
                guide_address(name)
            )
        })
        .collect();
    format!(
        "<details class=\"g-menu-small\">\n<summary>Guide <span>{}. {}</span></summary>\n<ol class=\"g-pages\">\n{items}</ol>\n</details>\n<nav class=\"g-menu\" aria-label=\"Guide\">\n<p class=\"g-menu-title\">Guide</p>\n<ol class=\"g-pages\">\n{items}</ol>\n</nav>",
        current + 1,
        GUIDE[current].1
    )
}

/// The link to the page after `current`, or nothing on the last page.
fn guide_next(current: usize) -> String {
    GUIDE.get(current + 1).map_or_else(String::new, |(name, title)| {
        format!(
            "<a class=\"g-next\" href=\"{}\"><span class=\"g-next-label\">Next</span><span class=\"g-next-name\">{title} <span class=\"arrow\" aria-hidden=\"true\">&rarr;</span></span></a>",
            guide_address(name)
        )
    })
}

/// The text between `start` and `end` after the first `start`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let rest = &text[text.find(start)? + start.len()..];
    Some(&rest[..rest.find(end)?])
}

/// The head of a page: the part `head.html`, with the title and the
/// description of the page for the previews of a link.
fn head(part: &str, page: &str) -> String {
    let title = between(page, "<title>", "</title>").unwrap_or(NAME);
    let mut head = format!(
        "{}\n<meta property=\"og:title\" content=\"{title}\">",
        part.trim_end()
    );
    if let Some(description) = between(page, "<meta name=\"description\" content=\"", "\"") {
        head.push_str(&format!(
            "\n<meta property=\"og:description\" content=\"{description}\">"
        ));
    }
    head
}

/// One page with its parts and tokens. `guide` is the place of a page of
/// the guide.
fn page(root: &Path, version: &str, source: &str, guide: Option<usize>) -> Result<String, Error> {
    let source = source_text(root, source)?;
    let current = if guide.is_some() {
        " aria-current=\"page\""
    } else {
        ""
    };
    let mut text = source
        .replace(
            "{{HEAD}}",
            &head(&source_text(root, "parts/head.html")?, &source),
        )
        .replace(
            "{{BAR}}",
            source_text(root, "parts/bar.html")?
                .trim_end()
                .replace("{{GUIDE_CURRENT}}", current)
                .as_str(),
        )
        .replace("{{FOOT}}", source_text(root, "parts/foot.html")?.trim_end())
        .replace(
            "{{PLATFORMS}}",
            source_text(root, "parts/platforms.html")?.trim_end(),
        )
        .replace(
            "{{PROMPT}}",
            source_text(root, "parts/prompt.html")?.trim_end(),
        )
        .replace("{{LICENCE}}", &licence_line(version));
    if let Some(at) = guide {
        text = text
            .replace("{{GUIDE_MENU}}", &guide_menu(at))
            .replace("{{GUIDE_NEXT}}", &guide_next(at));
    }
    let text = text.replace("{{NAME_UPPER}}", &NAME.to_ascii_uppercase());
    Ok(named(&text, version))
}

/// The page of a live map: the view of `version` with a snapshot in its
/// data block. The data block is not a script that runs, so the content
/// policy of the service allows it.
fn example(root: &Path, version: &str, data: &str, framework: &str) -> Result<String, Error> {
    let snapshot = named(&source_text(root, data)?, version);
    let [(_, html), ..] = service::files(version);
    let script = format!("<script src=\"/v/{version}/view.js\"></script>");
    Ok(html
        .replacen(
            &format!("<title>{NAME}</title>"),
            &format!("<title>The map of a bike workshop in {framework}: {NAME}</title>"),
            1,
        )
        .replacen(&script, &format!("{}\n{script}", data_block(&snapshot)), 1))
}

/// The sitemap: the pages of the site for a search engine (D696). The
/// error pages, the live map and the shared maps are not in it.
fn sitemap() -> String {
    let guide = GUIDE.iter().map(|(name, _)| guide_address(name));
    let urls: String = ["/".to_owned(), "/privacy".to_owned()]
        .into_iter()
        .chain(guide)
        .map(|path| format!("<url><loc>https://{NAME}.dev{path}</loc></url>\n"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    )
}

/// The files of a folder of the sources, by name.
fn folder(root: &Path, name: &str) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let path = root.join(SITE).join(name);
    let entries = fs::read_dir(&path).map_err(|source| Error::Read {
        path: path.clone(),
        source,
    })?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|file| !file.starts_with('.'))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|file| Ok((format!("{name}/{file}"), read(&path.join(&file))?)))
        .collect()
}

/// The files of `site/`, by their path under the assets.
pub fn site_files(root: &Path, version: &str) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for name in PAGES {
        files.push((
            format!("site/{name}"),
            page(root, version, name, None)?.into_bytes(),
        ));
    }
    for (at, (name, _)) in GUIDE.iter().enumerate() {
        let source = format!("guide/{name}.html");
        files.push((
            format!("site/{source}"),
            page(root, version, &source, Some(at))?.into_bytes(),
        ));
    }
    let mut style = String::new();
    for name in STYLES {
        style.push_str(&source_text(root, &format!("css/{name}.css"))?);
    }
    files.push((
        "site/site.css".to_owned(),
        named(&style, version).into_bytes(),
    ));
    let comment = licence_line(version)
        .replacen("<!--", "/*", 1)
        .replacen("-->", "*/", 1);
    let script = format!(
        "{comment}\n{}",
        named(&source_text(root, "site.js")?, version)
    );
    files.push(("site/site.js".to_owned(), script.into_bytes()));
    for name in COPIED_FOLDERS {
        for (path, bytes) in folder(root, name)? {
            files.push((format!("site/{path}"), bytes));
        }
    }
    for name in COPIED_FILES {
        files.push((format!("site/{name}"), read(&root.join(SITE).join(name))?));
    }
    for name in TEXTS {
        let text = source_text(root, name)?.replace("{{NAME_UPPER}}", &NAME.to_ascii_uppercase());
        files.push((format!("site/{name}"), named(&text, version).into_bytes()));
    }
    files.push(("site/sitemap.xml".to_owned(), sitemap().into_bytes()));
    for (name, data, framework) in EXAMPLES {
        let page = example(root, version, data, framework)?;
        files.push((format!("site/{name}"), page.into_bytes()));
    }
    Ok(files)
}

#[cfg(test)]
mod tests;
