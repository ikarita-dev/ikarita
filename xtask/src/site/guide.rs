//! The pages of the guide of the site (14e "The guide"): their order, the
//! menu and the link to the next page. The guide itself is short; each
//! other detail is in the Docs (`site/docs.rs`).

/// The pages of the guide in their order: the name of the file and of the
/// address (`/guide/<name>`; the first is `/guide/`), and the title.
pub const GUIDE: [(&str, &str); 7] = [
    ("start", "Start"),
    ("the-architecture-now", "The architecture now"),
    ("what-each-part-does", "What each part does"),
    ("see-a-change", "What changed"),
    ("what-a-change-impacts", "What a change impacts"),
    ("share-with-your-team", "Share with your team"),
    ("use-it-with-your-agent", "Use it with your agent"),
];

/// The pages of the older reference (39a) and of an older guide. Each one
/// stays at its address with a link for each of its old sections: a
/// browser never sends the part after `#`, so a redirect of the service
/// cannot find the section. They are not in the menu and not in the
/// sitemap. The service sends three other old pages to their one new
/// place (`MOVED` of `share-service/src/site.rs`).
pub const MOVED: [(&str, &str); 7] = [
    ("install-and-set-up", "Install and set up"),
    ("marks-and-words", "Marks and words of the map"),
    ("languages-and-frameworks", "Languages and frameworks"),
    ("keep-it-current", "Keep it current"),
    ("agents-and-json", "Agents and JSON"),
    ("limits", "Limits"),
    ("read-the-map", "Read the map"),
];

/// The address of a page of the guide.
pub fn guide_address(name: &str) -> String {
    if name == GUIDE[0].0 {
        "/guide/".to_owned()
    } else {
        format!("/guide/{name}")
    }
}

/// The items of one part of the menu, with the mark of the page `current`.
fn items(pages: &[(&str, &str)], current: &str) -> String {
    pages
        .iter()
        .map(|(name, title)| {
            let mark = if *name == current {
                " aria-current=\"page\""
            } else {
                ""
            };
            format!(
                "<li><a href=\"{}\"{mark}>{title}</a></li>\n",
                guide_address(name)
            )
        })
        .collect()
}

/// The words of the closed menu of a narrow window: where the reader is.
fn place(current: &str) -> String {
    GUIDE
        .iter()
        .position(|(name, _)| *name == current)
        .map_or_else(
            || "Guide".to_owned(),
            |at| format!("Guide <span>{}. {}</span>", at + 1, GUIDE[at].1),
        )
}

/// The menu for the page `current`: a `details` element for a narrow
/// window and a `nav` for a wide one, with the same list.
pub fn guide_menu(current: &str) -> String {
    let lists = format!(
        "<ol class=\"g-pages\">\n{}</ol>\n<p class=\"g-more\"><a href=\"/docs/\">Every detail is in Docs</a></p>\n",
        items(&GUIDE, current)
    );
    format!(
        "<details class=\"g-menu-small\">\n<summary>{}</summary>\n{lists}</details>\n<nav class=\"g-menu\" aria-label=\"Guide\">\n<p class=\"g-menu-title\">Guide</p>\n{lists}</nav>",
        place(current)
    )
}

/// The link to the page after `current`, or nothing on the last page of
/// the guide and on a page that moved.
pub fn guide_next(current: &str) -> String {
    let next = GUIDE
        .iter()
        .position(|(name, _)| *name == current)
        .and_then(|at| GUIDE.get(at + 1));
    next.map_or_else(String::new, |(name, title)| {
        format!(
            "<a class=\"g-next\" href=\"{}\"><span class=\"g-next-label\">Next</span><span class=\"g-next-name\">{title} <span class=\"arrow\" aria-hidden=\"true\">&rarr;</span></span></a>",
            guide_address(name)
        )
    })
}
