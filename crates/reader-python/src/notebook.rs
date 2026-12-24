use ikarita_model::Comments;
use serde::{Deserialize, Serialize};

use self::json::{Json, Raw, plain};
use crate::parse::Doc;

mod json;

/// The sign before the first line of the text of a notebook: no file of
/// Python starts with it.
const MARK: char = '\u{1}';

/// The largest notebook that the reader reads: its outputs hold pictures
/// (32g).
pub(crate) const LIMIT: u64 = 16 << 20;

/// What the reader knows of a notebook beside its code.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Head {
    /// Its first heading, with the paragraph after it.
    pub doc: Option<Doc>,
    /// True when a cell is no Python that can be read.
    pub partial: bool,
    /// True for a notebook of another language.
    pub foreign: bool,
}

/// One line of a cell.
struct Line<'t> {
    raw: Raw<'t>,
    text: String,
}

struct Cell<'t> {
    code: bool,
    lines: Vec<Line<'t>>,
}

struct Notebook<'t> {
    foreign: bool,
    cells: Vec<Cell<'t>>,
}

/// The cells of a notebook; `None` for a text that is no notebook. Only the
/// type and the source of a cell are kept, never an output.
fn read(text: &str) -> Option<Notebook<'_>> {
    let mut foreign = false;
    let mut cells = Vec::new();
    let mut is_notebook = false;
    Json::new(text).object(|key, json| match key {
        "metadata" => json.object(|key, json| match key {
            "kernelspec" | "language_info" => json.object(|key, json| {
                let names = matches!(key, "language" | "name");
                match names.then(|| json.string()).flatten() {
                    Some(name) => {
                        let name = name.text.to_ascii_lowercase();
                        let other = ["r", "ir", "julia", "scala", "bash", "javascript"];
                        foreign |= other.contains(&name.as_str()) || name.starts_with("julia-");
                        Some(())
                    }
                    None => json.skip(),
                }
            }),
            _ => json.skip(),
        }),
        "cells" => {
            is_notebook = true;
            json.list(|json| {
                let mut cell = Cell {
                    code: false,
                    lines: Vec::new(),
                };
                let mut markdown = false;
                json.object(|key, json| {
                    match key {
                        "cell_type" => {
                            let kind = json.string()?.text;
                            cell.code = kind == "code";
                            markdown = kind == "markdown";
                        }
                        "source" => {
                            let lines = &mut cell.lines;
                            let is_list = json.list(|json| {
                                let raw = json.string()?;
                                lines.push(Line {
                                    raw,
                                    text: plain(raw.text).0,
                                });
                                Some(())
                            })?;
                            if !is_list {
                                let raw = json.string()?;
                                lines.push(Line {
                                    raw,
                                    text: plain(raw.text).0,
                                });
                            }
                        }
                        _ => json.skip()?,
                    }
                    Some(())
                })?;
                if cell.code || markdown {
                    cells.push(cell);
                }
                Some(())
            })
            .map(|_| ())
        }
        _ => json.skip(),
    })?;
    is_notebook.then_some(Notebook { foreign, cells })
}

/// The title of a notebook and the first paragraph after it: its first
/// heading of level 1, else the first heading or paragraph before its code.
/// A smaller heading between two code cells is the title of a step.
fn doc(cells: &[Cell<'_>]) -> Option<Doc> {
    let has_title = |cell: &Cell<'_>| {
        let mut lines = cell.lines.iter().flat_map(|line| line.text.lines());
        !cell.code && lines.any(|line| line.starts_with("# "))
    };
    let start = cells.iter().position(has_title);
    let code = cells.iter().position(|cell| cell.code);
    let cells = match start {
        Some(start) => &cells[start..],
        None => &cells[..code.unwrap_or(cells.len())],
    };
    let mut title: Option<(String, u32)> = None;
    let mut first: Option<(String, u32)> = None;
    for cell in cells.iter().filter(|cell| !cell.code) {
        let mut paragraph: Option<(String, u32, u32)> = None;
        let mut fence = false;
        let lines = cell
            .lines
            .iter()
            .flat_map(|line| line.text.lines().map(|text| (text.trim(), line.raw.line)))
            .chain([("", 0)]);
        for (text, line) in lines {
            fence ^= text.starts_with("```");
            let heading = text.strip_prefix('#').filter(|_| !fence);
            let heading = heading.map(|rest| rest.trim_matches(['#', ' ']));
            // Before a title of level 1, nothing counts.
            if start.is_some() && title.is_none() && !text.starts_with("# ") {
                continue;
            }
            // A picture, a badge, a table or a piece of HTML is no text.
            let other = fence || text.starts_with(['<', '|', '!', '[', '`', '>', '-', '*', '$']);
            if text.is_empty() || heading.is_some() || other {
                if let Some((words, from, to)) = paragraph.take() {
                    match &title {
                        Some((title, at)) => {
                            return Some(Doc {
                                text: format!("{title}\n\n{words}"),
                                first_line: *at,
                                last_line: to,
                            });
                        }
                        None => {
                            first.get_or_insert((words, from));
                        }
                    }
                }
                if let Some(heading) = heading.filter(|heading| !heading.is_empty()) {
                    if let Some((title, at)) = title {
                        // A heading with no paragraph after it.
                        return Some(Doc {
                            text: title,
                            first_line: at,
                            last_line: at,
                        });
                    }
                    title = Some((heading.to_owned(), line));
                }
            } else {
                match &mut paragraph {
                    Some((words, _, to)) => {
                        words.push(' ');
                        words.push_str(text);
                        *to = line;
                    }
                    None => paragraph = Some((text.to_owned(), line, line)),
                }
            }
        }
    }
    let (text, line) = title.or(first)?;
    Some(Doc {
        text,
        first_line: line,
        last_line: line,
    })
}

/// A line of a cell as Python: a command of IPython is no code. In a block,
/// `pass` takes its place.
fn python(line: &str) -> String {
    let code = line.trim_end();
    let start = code.trim_start();
    let command = start.starts_with(['%', '!', '?'])
        || (start.ends_with('?') && !start.contains('#'))
        || start.contains("= !")
        || start.contains("= %");
    if !command {
        return code.to_owned();
    }
    let space = &code[..code.len() - start.len()];
    if space.is_empty() {
        String::new()
    } else {
        format!("{space}pass")
    }
}

/// True for a cell of another language: `%%bash`, `%%html`.
fn is_other(cell: &Cell<'_>) -> bool {
    let first = cell.lines.iter().map(|line| line.text.trim());
    let first = first.into_iter().find(|text| !text.is_empty());
    first
        .and_then(|text| text.strip_prefix("%%"))
        .is_some_and(|magic| {
            let name = magic.split_whitespace().next().unwrap_or_default();
            !matches!(name, "time" | "timeit" | "capture" | "prun")
        })
}

/// The code of a notebook as a text of Python, each line at its line of the
/// JSON file, so a place in it is a place in the file. `is_good` says if a
/// cell alone can be read: a bad cell costs only itself.
pub(crate) fn text(file: &str, mut is_good: impl FnMut(&str) -> bool) -> Option<String> {
    let notebook = read(file)?;
    let mut head = Head {
        doc: doc(&notebook.cells),
        partial: false,
        foreign: notebook.foreign,
    };
    let mut lines: Vec<String> = Vec::new();
    for cell in notebook.cells.iter().filter(|cell| cell.code) {
        if head.foreign || is_other(cell) {
            continue;
        }
        let code: Vec<String> = cell.lines.iter().map(|line| python(&line.text)).collect();
        // A tool can write a whole cell on one line: its places are lost.
        let mut last = lines.len();
        let in_lines = cell.lines.iter().all(|line| {
            let at = usize::try_from(line.raw.line).unwrap_or(usize::MAX);
            let one = !line.text.trim_end_matches('\n').contains('\n');
            let after = at > last.max(1);
            last = at;
            one && after
        });
        if !in_lines || !is_good(&code.join("\n")) {
            head.partial = true;
            continue;
        }
        for (line, code) in cell.lines.iter().zip(code) {
            let at = usize::try_from(line.raw.line).unwrap_or(usize::MAX);
            lines.resize(at, String::new());
            lines[at - 1] = code;
        }
    }
    let head = serde_json::to_string(&head).ok()?;
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines[0] = format!("{MARK}{head}");
    Some(lines.join("\n"))
}

/// The head of the text of a notebook, and its code; `None` for the text of
/// a file of Python.
pub(crate) fn split(text: &str) -> Option<(Head, String)> {
    let rest = text.strip_prefix(MARK)?;
    let (head, code) = rest.split_once('\n').unwrap_or((rest, ""));
    Some((serde_json::from_str(head).ok()?, format!("\n{code}")))
}

/// All of a notebook but the code of its code cells: a new run changes the
/// outputs, and that is no change of the code (29a, D638). `of_code` gives
/// the comments of one cell.
pub(crate) fn comments(text: &str, of_code: impl Fn(&str) -> Option<Comments>) -> Option<Comments> {
    let notebook = read(text)?;
    let mut found = Comments::default();
    let mut end = 0;
    for cell in notebook.cells.iter().filter(|cell| cell.code) {
        let mut code = String::new();
        let mut places: Vec<usize> = Vec::new();
        for line in &cell.lines {
            // The line break of the file between two lines of code stays.
            let start = line.raw.start;
            match text.get(end..start)?.find('\n').map(|at| end + at) {
                Some(at) => found.comments.extend([end..at, at + 1..start]),
                None => found.comments.push(end..start),
            }
            let raw = line.raw.text;
            end = start + raw.strip_suffix("\\n").unwrap_or(raw).len();
            code.push_str(&line.text);
            places.extend(plain(raw).1.into_iter().map(|at| start + at));
        }
        places.push(end);
        for range in of_code(&code).unwrap_or_default().comments {
            let place = |at: usize| places.get(at).copied();
            found
                .comments
                .extend(Some(place(range.start)?..place(range.end)?.min(end)));
        }
    }
    found.comments.push(end..text.len());
    found.comments.retain(|range| range.start < range.end);
    found.comments.sort_by_key(|range| range.start);
    Some(found)
}

#[cfg(test)]
mod tests;
