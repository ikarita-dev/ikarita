//! The names and the descriptions of a repository are data: they make no
//! link, call no person and break no table (37a).

use pulldown_cmark::{Event, Options, Parser, Tag};

use super::*;

#[test]
fn the_words_of_the_repository_call_no_person_and_break_no_table() {
    let mut own = change(
        vec![part("a|b`@octocat`.rs", &[])],
        vec![url("/x\n\n<script>@octocat")],
    );
    own.parts[0].description =
        Some("<b>Ask</b> @octocat | see https://a.example\n\n# Title".to_owned());
    own.new = vec![(url("/n`|"), vec!["GET<b>".to_owned()])];
    own.gaps = BTreeSet::from([RouteGap::Libraries(vec!["`@octocat".to_owned()])]);
    let said = text(&own);
    let row = said
        .lines()
        .find(|line| line.contains("octocat`.rs"))
        .expect("a row");
    assert_eq!(
        row,
        "| `` a\\|b`@octocat`.rs ``<br>&lt;b&gt;Ask&lt;/b&gt; `@octocat` \\| see `https://a.example` `#` Title |"
    );
    assert!(said.contains("- `/x <script>@octocat`\n"));
    assert!(said.contains("- New URL: `` /n`| `` (GET&lt;b&gt;)\n"));
}

/// A reader of Markdown finds only the HTML and the link of the tool, and
/// each call to a person only inside code.
#[test]
fn a_reader_of_markdown_finds_nothing_that_the_repository_made() {
    let hostile = [
        "x@octocat <!-- a --> <img src=x onerror=y> [a](https://a.example) ![b](//b.example)",
        "`` @octocat ``` </details> <summary>",
        "a | b \\| @octocat\r\n\r\n# Title\n- item\n```\ncode",
        "\\` @octocat \\`` <https://a.example> [r][s]\n\n[s]: https://a.example",
        "</code> @octocat &commat;octocat https://a.example/@octocat \u{2028}| --- |",
        "at x(www.a.example/b) a_www.a.example a*www.a.example a~www.a.example x(ftp://a.example)",
        "$`@octocat`$ ~~a~~ **b** <b>c</b> &lt;d&gt; octo@a.example mailto:octo@a.example",
    ];
    let used: Vec<Url> = hostile.iter().map(|text| url(text)).collect();
    let mut parts: Vec<TouchedPart> = hostile.iter().map(|text| part(text, &used)).collect();
    for (own, text) in parts.iter_mut().zip(hostile) {
        own.description = Some(text.to_owned());
    }
    let rows = parts.len();
    let mut own = change(parts, used.clone());
    own.perhaps = used.clone();
    own.new = hostile
        .iter()
        .map(|text| (url(text), vec![(*text).to_owned()]))
        .collect();
    own.differences = vec![Difference {
        labels: hostile.iter().map(|text| (*text).to_owned()).collect(),
        new: hostile
            .iter()
            .map(|text| Used {
                what: WayUse::Reads((*text).to_owned()),
                sure: true,
                label: None,
                paths: Vec::new(),
            })
            .collect(),
        no_longer: Vec::new(),
    }];
    let said = text(&own);
    let is_ours = |html: &str| {
        let html = html.trim();
        ["<br>", "<sub>", "</sub>", "</details>"].contains(&html)
            || html.starts_with("<details><summary>")
            || html == format!("<!-- {NAME}: this comment is updated at each push -->")
    };
    let mut table_rows = 0;
    // GitHub makes a link of a bare address in a text outside code.
    let mut line = String::new();
    for event in Parser::new_ext(
        &said,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
    ) {
        match event {
            Event::Html(html) | Event::InlineHtml(html) => {
                assert!(is_ours(&html), "{html}\n{said}");
            }
            Event::Text(words) => {
                // A backslash in the comment ends a text of this reader.
                line.push_str(&words.to_ascii_lowercase());
                for sign in ["@", "www.", "://"] {
                    assert!(!line.contains(sign), "{line}\n{said}");
                }
                continue;
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                assert_eq!(&*dest_url, format!("https://{NAME}.dev"));
            }
            Event::Start(Tag::TableRow) => table_rows += 1,
            Event::Start(
                Tag::Image { .. }
                | Tag::Heading { .. }
                | Tag::CodeBlock(_)
                | Tag::Emphasis
                | Tag::Strikethrough,
            ) => panic!("{said}"),
            _ => {}
        }
        line.clear();
    }
    assert_eq!(table_rows, rows, "{said}");
}
