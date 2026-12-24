//! A Markdown file as a small tree of JSON that the page draws (34a, "The
//! tree"). A node is a text, or `[<name>, <values>?, <node>...]`. The names
//! are a fixed list; HTML of the file only ever gives text.

use std::collections::HashMap;

use pulldown_cmark::{Alignment, BlockQuoteKind, Event, LinkType, Options, Parser, Tag, TagEnd};
use serde_json::{Value, json};

use super::html;
use super::links::short;

/// The most levels of blocks and marks inside each other.
const DEPTH: usize = 64;
/// The most nodes: a browser draws this in about one second.
const NODES: usize = 50_000;

const DEEP: &str =
    "This document has more than 64 levels inside each other, so here is its plain text.";
const LONG: &str = "This document has more than 50 000 elements, so here is its plain text.";

/// True for a file that shows as a formatted document.
pub fn is_markdown(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [".md", ".mdx", ".markdown"]
        .iter()
        .any(|end| name.ends_with(end))
}

/// The tree that is made: each open node is a list, the first is the
/// document.
struct Maker {
    open: Vec<Vec<Value>>,
    nodes: usize,
    /// The alignment of the columns of the open table, and the next column.
    columns: Vec<Alignment>,
    column: usize,
    head: bool,
    /// How many headings have a name.
    names: HashMap<String, usize>,
}

impl Maker {
    fn start(&mut self, name: &str) {
        self.open.push(vec![json!(name)]);
        self.nodes += 1;
    }

    fn start_with(&mut self, name: &str, values: Value) {
        self.start(name);
        self.push(values);
    }

    fn push(&mut self, node: Value) {
        if let Some(list) = self.open.last_mut() {
            list.push(node);
        }
    }

    fn text(&mut self, text: &str) {
        if let Some(list) = self.open.last_mut() {
            // The name of the node is no text of it.
            if let (true, Some(Value::String(before))) = (list.len() > 1, list.last_mut()) {
                before.push_str(text);
            } else {
                list.push(json!(text));
            }
        }
    }

    fn end(&mut self) {
        if let (true, Some(node)) = (self.open.len() > 1, self.open.pop()) {
            self.push(Value::Array(node));
        }
    }

    fn leaf(&mut self, node: Value) {
        self.nodes += 1;
        self.push(node);
    }
}

/// The tree of the text; `link` gives the values of a link. An error is
/// the sentence that says why the page shows the plain text.
///
/// # Errors
///
/// More than `DEPTH` levels or `NODES` nodes.
pub fn tree(text: &str, link: impl Fn(&str) -> Value) -> Result<Value, &'static str> {
    let (front, text) = front_matter(text);
    let mut maker = Maker {
        open: vec![vec![json!("document")]],
        nodes: 0,
        columns: Vec::new(),
        column: 0,
        head: false,
        names: HashMap::new(),
    };
    let title = front.and_then(title);
    if let Some(front) = front {
        maker.leaf(json!(["front", { "title": title }, front]));
    }
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_GFM;
    for event in Parser::new_ext(text, options) {
        match event {
            Event::Start(tag) => start(&mut maker, tag, &link),
            Event::End(tag) => end(&mut maker, tag),
            Event::Text(text) | Event::Html(text) => maker.text(&text),
            Event::Code(text) => maker.leaf(json!(["code", &*text])),
            // A tag in a line is left out; a break is a break.
            Event::InlineHtml(tag) => {
                if tag.to_ascii_lowercase().starts_with("<br") {
                    maker.leaf(json!(["br"]));
                }
            }
            Event::FootnoteReference(name) => maker.leaf(json!(["sup", &*name])),
            Event::SoftBreak => maker.text("\n"),
            Event::HardBreak => maker.leaf(json!(["br"])),
            Event::Rule => maker.leaf(json!(["hr"])),
            Event::TaskListMarker(done) => maker.leaf(json!(["task", { "done": done }])),
            // Not turned on.
            Event::InlineMath(text) | Event::DisplayMath(text) => maker.text(&text),
        }
        if maker.open.len() > DEPTH {
            return Err(DEEP);
        }
        if maker.nodes > NODES {
            return Err(LONG);
        }
    }
    let mut document = maker.open.pop().unwrap_or_default();
    document.remove(0);
    // A document whose only title is in its front matter.
    let is_title = |node: &Value| node.get(0) == Some(&json!("h1"));
    if let (Some(title), false) = (title, document.iter().any(is_title)) {
        document.insert(1, json!(["h1", title]));
    }
    Ok(Value::Array(document))
}

fn start(maker: &mut Maker, tag: Tag, link: &impl Fn(&str) -> Value) {
    match tag {
        Tag::Paragraph => maker.start("p"),
        Tag::Heading { level, .. } => maker.start(&level.to_string()),
        Tag::BlockQuote(kind) => {
            maker.start("blockquote");
            if let Some(kind) = kind {
                maker.leaf(json!(["p", ["strong", alert(kind)]]));
            }
        }
        Tag::CodeBlock(_) => maker.start("pre"),
        Tag::HtmlBlock => maker.start("html"),
        Tag::List(Some(first)) => maker.start_with("ol", json!({ "start": first })),
        Tag::List(None) => maker.start("ul"),
        Tag::Item => maker.start("li"),
        Tag::FootnoteDefinition(name) => {
            maker.start("note");
            maker.leaf(json!(["sup", &*name]));
        }
        Tag::Table(columns) => {
            maker.columns = columns;
            maker.start("table");
        }
        Tag::TableHead => {
            maker.start("thead");
            maker.start("tr");
            (maker.head, maker.column) = (true, 0);
        }
        Tag::TableRow => {
            maker.start("tr");
            maker.column = 0;
        }
        Tag::TableCell => {
            maker.start(if maker.head { "th" } else { "td" });
            let align = match maker.columns.get(maker.column) {
                Some(Alignment::Center) => Some("center"),
                Some(Alignment::Right) => Some("right"),
                _ => None,
            };
            if let Some(align) = align {
                maker.push(json!({ "align": align }));
            }
            maker.column += 1;
        }
        Tag::Emphasis => maker.start("em"),
        Tag::Strong => maker.start("strong"),
        Tag::Strikethrough => maker.start("del"),
        Tag::Link {
            link_type: LinkType::Email,
            dest_url,
            ..
        } => maker.start_with("a", link(&format!("mailto:{dest_url}"))),
        Tag::Link { dest_url, .. } => maker.start_with("a", link(&dest_url)),
        // Never loaded: its other text and its address.
        Tag::Image { dest_url, .. } => {
            maker.start_with("img", json!({ "address": short(&dest_url) }));
        }
        // Not turned on.
        Tag::MetadataBlock(_)
        | Tag::DefinitionList
        | Tag::DefinitionListTitle
        | Tag::DefinitionListDefinition
        | Tag::Superscript
        | Tag::Subscript => maker.start("p"),
    }
}

fn end(maker: &mut Maker, tag: TagEnd) {
    match tag {
        TagEnd::TableHead => {
            maker.head = false;
            maker.end();
        }
        TagEnd::Heading(_) => {
            let words = maker.open.last().map(|node| words(&node[1..]));
            let name = maker.name(&words.unwrap_or_default());
            if let Some(node) = maker.open.last_mut() {
                node.insert(1, json!({ "name": name }));
            }
        }
        TagEnd::HtmlBlock => {
            let node = maker.open.pop().unwrap_or_default();
            for node in html::blocks(&words(&node[1..])) {
                maker.leaf(node);
            }
            return;
        }
        // A paragraph with only tags of HTML.
        TagEnd::Paragraph => {
            let is_empty = |node: &Vec<Value>| {
                node[1..].iter().all(|item| match item {
                    Value::String(text) => text.trim().is_empty(),
                    item => item.get(0) == Some(&json!("br")),
                })
            };
            if maker.open.len() > 1 && maker.open.last().is_some_and(is_empty) {
                maker.open.pop();
                return;
            }
        }
        _ => {}
    }
    maker.end();
}

impl Maker {
    /// The name of a heading for a link `#<name>`, as GitHub makes it.
    fn name(&mut self, words: &str) -> String {
        let name: String = words
            .to_lowercase()
            .chars()
            .filter_map(|c| match c {
                ' ' => Some('-'),
                '-' | '_' => Some(c),
                c => c.is_alphanumeric().then_some(c),
            })
            .collect();
        let count = self.names.entry(name.clone()).or_default();
        *count += 1;
        match *count {
            1 => name,
            count => format!("{name}-{}", count - 1),
        }
    }
}

/// The text of the nodes, with no name and no value.
fn words(nodes: &[Value]) -> String {
    nodes
        .iter()
        .map(|node| match node {
            Value::String(text) => text.clone(),
            Value::Array(node) => words(node.get(1..).unwrap_or_default()),
            _ => String::new(),
        })
        .collect()
}

fn alert(kind: BlockQuoteKind) -> &'static str {
    match kind {
        BlockQuoteKind::Note => "Note",
        BlockQuoteKind::Tip => "Tip",
        BlockQuoteKind::Important => "Important",
        BlockQuoteKind::Warning => "Warning",
        BlockQuoteKind::Caution => "Caution",
    }
}

/// The YAML front matter at the start of the text, and the rest. The parser
/// can find such a block also in the middle of a file, between two rules.
fn front_matter(text: &str) -> (Option<&str>, &str) {
    let Some(inside) = text.strip_prefix("---\n") else {
        return (None, text);
    };
    let mut at = 0;
    for line in inside.split_inclusive('\n') {
        if line.trim_end() == "---" {
            let front = inside[..at].trim_end();
            return (
                (!front.is_empty()).then_some(front),
                &inside[at + line.len()..],
            );
        }
        at += line.len();
    }
    (None, text)
}

/// The title of the front matter: the value of `title:` on one line.
fn title(front: &str) -> Option<&str> {
    let value = front.lines().find_map(|line| line.strip_prefix("title:"))?;
    let value = value.trim();
    let quoted = |quote| value.strip_prefix(quote)?.strip_suffix(quote);
    let value = quoted('"').or_else(|| quoted('\'')).unwrap_or(value);
    (!value.is_empty() && !value.starts_with(['|', '>', '[', '{'])).then_some(value)
}
