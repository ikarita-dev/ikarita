//! The text of the comment (37a): each first sentence, each limit, and the words of the repository in it.

use std::collections::BTreeSet;

use ikarita_core::{Difference, Known, PartState, Touched, TouchedPart, Url, Used, WayUse};
use ikarita_model::{FORMAT, Map, NAME, RouteGap, StableName, Unread};

use super::{Facts, Form, markdown};

/// The text of a stranger in a comment.
mod link;
mod safe;

fn name(text: &str) -> StableName {
    StableName::from_text(text)
}

fn url(path: &str) -> Url {
    Url {
        app: name("crate:shop"),
        path: path.to_owned(),
    }
}

fn urls(number: usize) -> Vec<Url> {
    (0..number).map(|at| url(&format!("/a/{at:04}"))).collect()
}

fn part(path: &str, used: &[Url]) -> TouchedPart {
    TouchedPart {
        part: Some(name("crate:shop")),
        path: path.to_owned(),
        description: None,
        state: PartState::Changed,
        urls: used.iter().cloned().collect(),
        lists: false,
    }
}

/// A change of these parts, with these URLs.
const COMMAND: &str = "ikarita open --since main";

fn change(parts: Vec<TouchedPart>, urls: Vec<Url>) -> Touched {
    Touched {
        parts,
        urls,
        runs: false,
        first: 0,
        ranked: false,
        others: Vec::new(),
        perhaps: Vec::new(),
        total: 9000,
        new: Vec::new(),
        lost: Vec::new(),
        differences: Vec::new(),
        known: Known::Follows,
        gaps: BTreeSet::new(),
        unread_before: Vec::new(),
        unread_after: Vec::new(),
    }
}

fn text_of(touched: &Touched, describes: bool, form: Form) -> String {
    let map = Map {
        format: FORMAT,
        parts: Vec::new(),
        relations: Vec::new(),
        not_looked_for: Vec::new(),
        left_out: Vec::new(),
        not_read: Vec::new(),
    };
    let facts = Facts {
        touched,
        map: &map,
        commit: "0123456789abcdef",
        uncommitted: false,
        describes,
        link: None,
        command: COMMAND,
    };
    markdown(&facts, form).expect("a text")
}

fn text(touched: &Touched) -> String {
    text_of(touched, false, Form::default())
}

fn first(touched: &Touched) -> String {
    text(touched).lines().nth(1).expect("a line").to_owned()
}

#[test]
fn a_small_change_is_complete_and_has_no_closed_list() {
    let used = urls(2);
    let touched = change(vec![part("app/a.rb", &used), part("app/b.rb", &[])], used);
    assert_eq!(
        text(&touched),
        format!(
            "<!-- {NAME}: this comment is updated at each push -->
**2 parts changed. 2 of 9000 URLs use them.**

| Changed part | URLs that use it |
| --- | ---: |
| `app/a.rb` | 2 |
| `app/b.rb` | – |

**Check these URLs.**

- `/a/0000`
- `/a/0001`

To see this change on the map, run `{COMMAND}` in this branch.

<sub>[{NAME}](https://{NAME}.dev) read the code of 0123456, with no LLM. A list can miss a URL.</sub>
"
        )
    );
}

#[test]
fn the_first_sentence_is_a_fact_for_each_thing_that_the_map_knows() {
    let one = || vec![part("a.rs", &[])];
    let two = || vec![part("a.rs", &[]), part("b.rs", &[])];
    let mut own = change(one(), urls(1));
    assert_eq!(first(&own), "**1 part changed. 1 of 9000 URLs uses it.**");
    own.runs = true;
    assert_eq!(
        first(&own),
        "**1 part changed. 1 of 9000 URLs runs the changed code.**"
    );
    own.urls = urls(6);
    assert_eq!(
        first(&own),
        "**1 part changed. 6 of 9000 URLs run the changed code.**"
    );
    own = change(two(), Vec::new());
    assert_eq!(first(&own), "**2 parts changed. No URL uses them.**");
    own.unread_after = vec![Unread::file("a/Cargo.toml")];
    assert_eq!(
        first(&own),
        format!("**2 parts changed. {NAME} does not know which URLs use them.**")
    );
    assert!(text(&own).contains(&format!(
        "\n{NAME} could not read `a/Cargo.toml` after this change. So it does not know all URLs.\n"
    )));
    own = change(two(), Vec::new());
    own.perhaps = urls(3);
    assert_eq!(
        first(&own),
        "**2 parts changed. Perhaps 3 of 9000 URLs use them.**"
    );
    own = change(one(), Vec::new());
    own.parts[0].lists = true;
    assert_eq!(first(&own), "**1 part changed. It only lists URLs.**");
    assert!(text(&own).contains("| `a.rs` | lists URLs |"));
}

#[test]
fn the_comment_says_what_it_does_not_know() {
    let mut own = change(vec![part("a.rs", &[])], Vec::new());
    own.known = Known::No(BTreeSet::new());
    let said = text(&own);
    assert!(said.contains(&format!(
        "**1 part changed. {NAME} does not know which URLs use it.**"
    )));
    assert!(said.contains(&format!(
        "{NAME} does not read the URLs of this framework yet."
    )));
    assert!(!said.contains("URLs that use it") && !said.contains("A list can miss"));
    let libraries = RouteGap::Libraries(vec!["utoipa-axum".to_owned()]);
    own.gaps = BTreeSet::from([libraries, RouteGap::Call]);
    own.known = Known::No(own.gaps.clone());
    let said = text(&own);
    assert!(said.contains(&format!(
        "{NAME} does not read the routes of `utoipa-axum` yet: many URLs can be missing."
    )));
    assert!(said.contains(&format!(
        "{NAME} does not know a route call of this app: URLs can be missing."
    )));
    own.urls = urls(2);
    assert_eq!(
        first(&own),
        "**1 part changed. At least 2 of 9000 URLs use it.**"
    );
    own = change(vec![part("a.rs", &[])], Vec::new());
    own.known = Known::NoUrl;
    assert_eq!(
        first(&own),
        format!("**1 part changed. {NAME} found no URL in this app.**")
    );
}

#[test]
fn a_change_of_no_part_has_no_comment() {
    let own = change(Vec::new(), Vec::new());
    let map = Map {
        format: FORMAT,
        parts: Vec::new(),
        relations: Vec::new(),
        not_looked_for: Vec::new(),
        left_out: Vec::new(),
        not_read: Vec::new(),
    };
    let facts = Facts {
        touched: &own,
        map: &map,
        commit: "0123456",
        uncommitted: false,
        describes: false,
        link: None,
        command: COMMAND,
    };
    assert_eq!(markdown(&facts, Form::default()), None);
}

#[test]
fn one_row_over_the_limit_is_open_and_more_are_closed() {
    let parts = |number: usize| -> Vec<TouchedPart> {
        (0..number)
            .map(|at| part(&format!("a{at}.rs"), &[]))
            .collect()
    };
    for (number, closed) in [(6, None), (7, None), (8, Some(2))] {
        let own = change(parts(number), urls(number));
        let said = text(&own);
        let more = closed.map(|more| format!("<summary>{more} more URLs</summary>"));
        assert_eq!(said.contains("<details>"), closed.is_some(), "{number}");
        assert!(more.is_none_or(|more| said.contains(&more)), "{number}");
    }
    let mut own = change(parts(8), urls(8));
    own.ranked = true;
    assert!(text(&own).contains("**Check these URLs first.** They use the most changed files."));
    own.first = 8;
    assert!(text(&own).contains("**Check these URLs first.** They run the changed code."));
    let short = text_of(&own, false, Form { short: true });
    assert!(!short.contains('<') || !short.contains("details"));
    assert!(short.contains("\n2 more URLs.\n") && short.contains("\n2 more changed parts.\n"));
}

#[test]
fn a_very_large_change_stays_in_the_limit_of_the_host() {
    let long = |at: usize| part(&format!("{}{at}.rs", "long/".repeat(60)), &[]);
    let used: Vec<Url> = (0..5000)
        .map(|at| url(&format!("/{at}/{}", "a".repeat(400))))
        .collect();
    let mut own = change((0..400).map(long).collect(), used.clone());
    let said = text(&own);
    assert!(said.len() < 60_000 && !said.contains("<details>"));
    assert!(said.contains("\n4994 more URLs.\n"));
    own = change(vec![part("a.rs", &[])], urls(5000));
    let said = text(&own);
    assert!(said.contains("<summary>4994 more URLs</summary>") && said.contains("\n+4794 more\n"));
    let open = said
        .split("<details>")
        .next()
        .expect("a start")
        .lines()
        .count();
    assert!(open < 25, "{open}");
}

#[test]
fn a_new_url_is_named_one_time_and_a_lost_one_is_not_called_gone() {
    let mut own = change(vec![part("a.rs", &[])], urls(3));
    own.new = vec![(url("/a/0001"), vec!["DELETE".to_owned(), "POST".to_owned()])];
    own.lost = vec![(url("/old"), Vec::new())];
    own.differences = vec![Difference {
        labels: vec!["POST /loans".to_owned(), "GET /loans".to_owned()],
        new: vec![
            Used {
                what: WayUse::Writes("notices".to_owned()),
                sure: true,
                label: None,
                paths: Vec::new(),
            },
            Used {
                what: WayUse::Reads("books".to_owned()),
                sure: false,
                label: None,
                paths: Vec::new(),
            },
        ],
        no_longer: vec![Used {
            what: WayUse::Calls(name("service:smtp")),
            sure: true,
            label: Some("e-mail".to_owned()),
            paths: Vec::new(),
        }],
    }];
    let said = text(&own);
    assert!(said.contains(&format!(
        "\n- New URL: `/a/0001` (DELETE, POST)\n- {NAME} no longer finds `/old`\n- `POST /loans` and 1 more URL: they can now write `notices`; perhaps they can now read `books`; they can no longer call `e-mail`.\n"
    )));
    assert_eq!(said.matches("/a/0001").count(), 1);
}

#[test]
fn a_missing_description_is_named_only_where_a_person_writes_them() {
    let mut own = change(vec![part("a.rs", &[]), part("b.rs", &[])], Vec::new());
    own.parts[0].description = Some("Keeps the loans, e.g. of books. It has more.".to_owned());
    assert!(!text(&own).contains("no description"));
    assert!(text(&own).contains("| `a.rs`<br>Keeps the loans, e.g. of books. |"));
    let said = text_of(&own, true, Form::default());
    assert!(said.contains("<sub>1 of 2 changed parts has no description. ["));
}
