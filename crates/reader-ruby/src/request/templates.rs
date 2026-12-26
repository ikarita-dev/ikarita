//! What a view names by a fixed text (33f): the partials that it renders,
//! and the files for the browser that it loads. The text of a view is read
//! line by line; no code runs.

use super::Views;
use super::views::{format, in_format};
use crate::apps::App;
use crate::parse::ShownKind;
use crate::paths::{at_or_below, below, folder_of, in_folder};

/// What one view names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Named<'a> {
    /// The path of another view.
    View(&'a str),
    /// The path of a file for the browser.
    Browser(&'a str),
}

/// The helpers that load a script or a style, each with the places of its
/// file. `*` is the name; a place that ends with `*.` takes any extension.
const HELPERS: [(&str, &[&str]); 5] = [
    ("javascript_importmap_tags", &["app/javascript/*."]),
    (
        "javascript_include_tag",
        &[
            "app/assets/javascripts/*.",
            "app/javascript/*.",
            "app/javascript/entrypoints/*.",
            "app/javascript/packs/*.",
            "public/javascripts/*.",
            "app/assets/builds/*.",
        ],
    ),
    ("javascript_pack_tag", &PACKS),
    ("vite_javascript_tag", &PACKS),
    ("vite_typescript_tag", &PACKS),
];
const PACKS: [&str; 6] = [
    "app/javascript/packs/*.",
    "app/javascript/entrypoints/*.",
    "app/frontend/entrypoints/*.",
    "app/frontend/packs/*.",
    "app/javascript/*.",
    "app/frontend/*.",
];
const STYLES: [&str; 4] = [
    "app/assets/stylesheets/*.",
    "app/assets/tailwind/*.",
    "public/stylesheets/*.",
    "app/assets/builds/*.",
];
/// The folders of the controllers of Stimulus.
const STIMULUS: [&str; 2] = [
    "app/javascript/controllers/*_controller.",
    "app/frontend/controllers/*_controller.",
];

/// The files of the repository that a view can name.
pub(super) struct Finder<'a, 'v> {
    pub repo: &'a [String],
    pub app: &'v App,
    pub views: &'v Views<'a>,
}

impl<'a> Finder<'a, '_> {
    /// The first file of the App in one of the places.
    fn first(&self, places: &[&str], name: &str) -> Option<&'a str> {
        // `application.js` and `application` are the same script.
        let ends = [".js", ".jsx", ".ts", ".tsx", ".mjs", ".css", ".scss"];
        let plain = ends.iter().find_map(|end| name.strip_suffix(end));
        let name = plain.unwrap_or(name);
        places.iter().find_map(|place| {
            let start = in_folder(&self.app.folder, &place.replace('*', name));
            let at = self.repo.partition_point(|path| *path < start);
            let found = self.repo.get(at)?;
            // `application.js`, not `application.old/x.js`.
            let is_file = found.starts_with(&start) && !found[start.len()..].contains('/');
            is_file.then_some(found.as_str())
        })
    }

    /// The names of one view, each with its line, in the order of the text.
    pub(super) fn of(&self, path: &str, text: &str) -> Vec<(u32, Named<'a>)> {
        let folder = folder_of(self.views.label(path));
        let mut found = Vec::new();
        for (line, number) in text.lines().zip(1..) {
            let start = line.trim_start();
            if ["-#", "<%#", "/ "]
                .iter()
                .any(|sign| start.starts_with(sign))
            {
                continue;
            }
            self.partials(folder, format(path), line, |view| {
                if view != path {
                    found.push((number, Named::View(view)));
                }
            });
            self.browser(line, |file| found.push((number, Named::Browser(file))));
        }
        found
    }

    /// The names in the code of a helper, a model or a job: a partial with
    /// its folder, and a controller of Stimulus.
    pub(super) fn of_code(&self, folder: &str, text: &str) -> Vec<(u32, Named<'a>)> {
        let mut found = Vec::new();
        let words = ["render", "partial", "controller"];
        if !words.iter().any(|word| text.contains(word)) {
            return found;
        }
        for (line, number) in text.lines().zip(1..) {
            if line.trim_start().starts_with('#') {
                continue;
            }
            self.partials(folder, "html", line, |view| {
                found.push((number, Named::View(view)))
            });
            self.stimulus(line, true, |file| {
                found.push((number, Named::Browser(file)));
            });
        }
        found
    }

    fn partials(&self, folder: &str, format: &str, line: &str, mut add: impl FnMut(&'a str)) {
        // Most lines name no partial: they need no more searches.
        if !line.contains("render") && !line.contains("partial") {
            return;
        }
        // Rails looks in the folder of the controller, which is the folder
        // of its views, then in the one of `ApplicationController`.
        let folders = [folder, "application"];
        let mut one = |kind, name: &str| {
            let views = self.views.of(kind, name, &folders);
            let views = in_format(views, format);
            views.first().into_iter().for_each(|view| add(view));
        };
        for word in ["render", "partial!"] {
            for rest in after(line, word) {
                let own = rest.trim_start_matches(['(', ' ']);
                if own.len() < rest.len()
                    && let Some(name) = quoted(own)
                {
                    one(ShownKind::Partial, name);
                }
            }
        }
        // `render form` of a form shows `_form` of the same folder.
        let mut forms = after(line, "render form");
        let ends = |rest: &str| rest.trim_matches([' ', ')', '%', '>', '-', '=']).is_empty();
        if forms.any(ends) {
            one(ShownKind::Partial, "form");
        }
        for word in ["partial:", ":partial =>", "layout:"] {
            // `layout:` of `render` is a partial, but not the one of a page.
            if word == "layout:" && !line.contains("render") {
                continue;
            }
            for name in after(line, word).filter_map(quoted) {
                one(ShownKind::Partial, name);
            }
        }
        if line.contains("render") {
            for name in after(line, "template:").filter_map(quoted) {
                one(ShownKind::Template, name);
            }
        }
    }

    fn browser(&self, line: &str, mut add: impl FnMut(&'a str)) {
        for (word, places) in HELPERS {
            for rest in after(line, word) {
                let mut names = names(rest);
                if names.is_empty() && word == "javascript_importmap_tags" {
                    names.push("application");
                }
                for name in names {
                    self.first(places, name).into_iter().for_each(&mut add);
                }
            }
        }
        for rest in after(line, "stylesheet_link_tag") {
            for name in names(rest) {
                let folder = in_folder(&self.app.folder, "app/assets/stylesheets");
                let file = match name {
                    // Propshaft: each style of the App.
                    ":app" => self
                        .first(&["app/assets/stylesheets/application."], "")
                        .or_else(|| {
                            let at = self.repo.partition_point(|path| *path < folder);
                            let first = self.repo.get(at).filter(|path| at_or_below(&folder, path));
                            first.map(String::as_str)
                        }),
                    "tailwind" => self.first(&STYLES[..3], "application"),
                    name => self.first(&STYLES, name),
                };
                file.into_iter().for_each(&mut add);
            }
        }
        let data = line.contains("data:") || line.contains("data =>");
        self.stimulus(line, data, &mut add);
        for word in ["src=", "href="] {
            for name in after(line, word).filter_map(quoted) {
                let name = name.split(['?', '#']).next().unwrap_or(name);
                let Some(name) = name.strip_prefix('/').filter(|name| !name.is_empty()) else {
                    continue;
                };
                let path = in_folder(&self.app.folder, &format!("public/{name}"));
                if let Ok(at) = self.repo.binary_search(&path) {
                    add(&self.repo[at]);
                }
            }
        }
    }

    /// `data-controller="menu"` and `data: { controller: "menu" }`.
    fn stimulus(&self, line: &str, data: bool, mut add: impl FnMut(&'a str)) {
        if !line.contains("controller") {
            return;
        }
        let plain = after(line, "data-controller=").filter_map(quoted);
        let helper = after(line, "controller:")
            .filter(|_| data)
            .filter_map(quoted);
        for name in plain.chain(helper).flat_map(str::split_whitespace) {
            let name = name.replace("--", "/").replace('-', "_");
            self.first(&STIMULUS, &name).into_iter().for_each(&mut add);
        }
    }

    /// The name of a file for the browser on a card: its path in its folder.
    pub(super) fn short(&self, path: &'a str) -> &'a str {
        let inside = below(&self.app.folder, path);
        ["app/javascript/", "app/frontend/", "app/assets/", "public/"]
            .iter()
            .find_map(|folder| inside.strip_prefix(folder))
            .unwrap_or(inside)
    }
}

/// The text after each place of a word in a line. A word inside a longer
/// one (`prerender`, `render_flash`) is another word.
fn after<'l>(line: &'l str, word: &str) -> impl Iterator<Item = &'l str> {
    let is_word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    let ends: Vec<usize> = line
        .match_indices(word)
        .filter(|(at, _)| !is_word(line[..*at].chars().next_back()))
        .map(|(at, _)| at + word.len())
        .filter(|end| word.ends_with([':', '=']) || !is_word(line[*end..].chars().next()))
        .collect();
    ends.into_iter().map(move |at| &line[at..])
}

/// The fixed text at the start: `"menu"`, with no code in it.
fn quoted(rest: &str) -> Option<&str> {
    let rest = rest.trim_start();
    let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let (name, _) = rest[1..].split_once(quote)?;
    let fixed = !name.is_empty() && !name.contains(['#', '<', '\\', '{']) && !name.contains("//");
    (fixed && !name.split('/').any(|piece| piece == "..")).then_some(name)
}

/// The names at the start of a list of arguments: `"a", "b", defer: true`.
/// A symbol keeps its `:`.
fn names(rest: &str) -> Vec<&str> {
    let mut rest = rest.trim_start_matches(['(', ' ']);
    let mut found = Vec::new();
    loop {
        let end = match rest.chars().next() {
            Some('"' | '\'') => {
                let Some(name) = quoted(rest) else { break };
                found.push(name);
                name.len() + 2
            }
            Some(':') => {
                let end = rest[1..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
                let end = end.map_or(rest.len(), |end| end + 1);
                if rest[end..].trim_start().starts_with("=>") {
                    break;
                }
                found.push(if &rest[..end] == ":app" {
                    ":app"
                } else {
                    &rest[1..end]
                });
                end
            }
            _ => break,
        };
        match rest[end..].trim_start().strip_prefix(',') {
            Some(next) => rest = next.trim_start(),
            None => break,
        }
    }
    found.retain(|name| !name.is_empty());
    found
}
