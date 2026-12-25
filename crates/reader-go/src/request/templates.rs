//! The templates of the Go code (33e, "The pages"): the ones of
//! `html/template`, by the name that the code gives, and the ones of templ.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};

use ikarita_model::page_files;
use ikarita_model::{ServedFact, StepFact, Stop};

use super::outline::{At, Call, Step};
use super::texts::is_fixed;
use super::values::Values;

mod names;

use names::{executes, is_html, library_names, parameters, sources};

/// The endings of the files that can be a template.
const ENDINGS: [&str; 7] = [
    ".html", ".tmpl", ".gohtml", ".tpl", ".htm", ".gotmpl", ".gotpl",
];

/// The folders whose files are no templates of the app.
const NOT_APP: [&str; 5] = ["node_modules", "vendor", "testdata", "tests", "test"];

/// The files of the tree.
pub(super) struct Files<'a> {
    pub all: &'a BTreeSet<&'a str>,
    pub read: &'a dyn Fn(&str) -> Option<String>,
}

/// A template file with the names that it gives and the ones that it uses.
struct Page {
    path: String,
    gives: Vec<String>,
    uses: Vec<String>,
    addresses: Vec<String>,
}

pub(super) struct Templates<'a> {
    files: &'a Files<'a>,
    pages: OnceCell<Vec<Page>>,
    /// The parameters of each function that are the name of a template.
    named: RefCell<HashMap<usize, Vec<bool>>>,
}

/// What one call shows.
#[derive(Default)]
pub(super) struct Shown {
    pub files: Vec<(String, bool)>,
    /// True when the name is not a fixed text.
    pub open: bool,
}

impl<'a> Templates<'a> {
    pub(super) fn new(files: &'a Files<'a>) -> Self {
        Templates {
            files,
            pages: OnceCell::new(),
            named: RefCell::default(),
        }
    }

    fn pages(&self) -> &[Page] {
        self.pages.get_or_init(|| {
            let is_page = |path: &&&str| {
                ENDINGS.iter().any(|end| path.ends_with(end))
                    && !path.split('/').any(|folder| NOT_APP.contains(&folder))
            };
            let pages = self.files.all.iter().filter(is_page).filter_map(|path| {
                let text = (self.files.read)(path)?;
                Some(Page {
                    path: (*path).to_owned(),
                    gives: named(&text, &["define", "block"]),
                    uses: named(&text, &["template", "block"]),
                    addresses: page_files::addresses(&text),
                })
            });
            pages.collect()
        })
    }

    /// The files of a name: the ones that define it, else the ones with
    /// this path, else the ones with this name and no ending.
    fn files_of(&self, name: &str) -> Vec<(String, bool)> {
        let name = name.trim_start_matches("./").trim_start_matches('/');
        if name.is_empty() || name.contains('*') {
            return Vec::new();
        }
        let below = |path: &str, name: &str| {
            path.strip_suffix(name)
                .is_some_and(|before| before.is_empty() || before.ends_with('/'))
        };
        let stem = |path: &str| {
            let at = path.rfind('/').map_or(0, |at| at + 1);
            let end = path[at..].find('.').map_or(path.len(), |end| at + end);
            path[..end].to_owned()
        };
        let pages = self.pages();
        let of = |is: &dyn Fn(&Page) -> bool| -> Vec<String> {
            let own = pages.iter().filter(|page| is(page));
            own.map(|page| page.path.clone()).collect()
        };
        let mut found = of(&|page| page.gives.iter().any(|own| own == name));
        if found.is_empty() {
            found = of(&|page| below(&page.path, name));
        }
        if found.is_empty() {
            found = of(&|page| below(&stem(&page.path), name));
        }
        let sure = found.len() == 1;
        found.into_iter().map(|path| (path, sure)).collect()
    }

    /// The templates that a call of a function shows.
    pub(super) fn shown(&self, values: &Values<'_, '_>, function: usize, call: &Call) -> Shown {
        let mut shown = Shown::default();
        let value = values.value(function, call.callee);
        let own = library_names(values, function, call, &value);
        for at in &own {
            let text = values.text(function, *at);
            if is_fixed(&text) {
                shown.files.extend(self.files_of(&text));
            } else if parameters(values, function, *at).is_empty() {
                shown.open = true;
            }
        }
        for (own, _) in values.functions(&value) {
            for at in self.name_args(values, own, call) {
                let text = values.text(function, at);
                if is_fixed(&text) {
                    shown.files.extend(self.files_of(&text));
                }
            }
        }
        if executes(&value)
            && let Some(Step::Select(on, _)) = values.index.step(function, call.callee)
        {
            let mut names = Vec::new();
            sources(values, function, *on, &mut HashSet::new(), &mut names);
            for name in names {
                shown.files.extend(self.files_of(&name));
            }
        }
        shown.files.sort();
        shown.files.dedup();
        shown
    }

    /// The arguments of a call that a function uses as the name of a
    /// template.
    fn name_args(&self, values: &Values<'_, '_>, to: usize, call: &Call) -> Vec<At> {
        let names = self.name_parameters(values, to);
        let Some(last) = names.len().checked_sub(1) else {
            return Vec::new();
        };
        let args = call.args.iter().enumerate();
        args.filter(|(number, _)| names[(*number).min(last)])
            .filter_map(|(_, arg)| *arg)
            .collect()
    }

    fn name_parameters(&self, values: &Values<'_, '_>, function: usize) -> Vec<bool> {
        if let Some(own) = self.named.borrow().get(&function) {
            return own.clone();
        }
        let item = values.index.functions[function].item;
        let mut found = vec![false; item.parameters.len()];
        self.named.borrow_mut().insert(function, found.clone());
        if found.is_empty() {
            return found;
        }
        for step in &item.steps {
            let mut names = Vec::new();
            match step {
                Step::Call(call) => {
                    let value = values.value(function, call.callee);
                    names.extend(library_names(values, function, call, &value));
                    for (own, _) in values.functions(&value) {
                        names.extend(self.name_args(values, own, call));
                    }
                }
                // `templates[name]`.
                Step::Element(list, Some(index)) => {
                    let list = values.ty(function, *list);
                    let element = list.and_then(|list| values.index.element(&list));
                    if element.is_some_and(|ty| is_html(&ty)) {
                        names.push(*index);
                    }
                }
                _ => {}
            }
            for name in names {
                for number in parameters(values, function, name) {
                    if let Some(own) = found.get_mut(number as usize) {
                        *own = true;
                    }
                }
            }
        }
        self.named.borrow_mut().insert(function, found.clone());
        found
    }

    /// The steps from the templates to the templates and to the scripts
    /// that they name, at each depth.
    pub(super) fn steps(
        &self,
        shown: BTreeSet<String>,
        served: &[ServedFact],
        folders: &[&str],
        steps: &mut BTreeSet<StepFact>,
    ) {
        let mut front: Vec<String> = shown.into_iter().collect();
        let mut done = BTreeSet::new();
        while let Some(path) = front.pop() {
            if !done.insert(path.clone()) {
                continue;
            }
            // A template of templ is not one of `html/template`.
            let page = self.pages().iter().find(|page| page.path == path);
            let addresses = match page {
                Some(page) => {
                    for name in &page.uses {
                        for (to, sure) in self.files_of(name) {
                            add(steps, &path, &to, sure);
                            front.push(to);
                        }
                    }
                    page.addresses.clone()
                }
                None => (self.files.read)(&path)
                    .map(|text| page_files::addresses(&text))
                    .unwrap_or_default(),
            };
            let holds = |path: &str| self.files.all.contains(path);
            for address in addresses {
                if let Some((to, sure)) = page_files::file(&address, folders, served, &holds) {
                    add(steps, &path, &to, sure);
                }
            }
        }
    }
}

fn add(steps: &mut BTreeSet<StepFact>, from: &str, to: &str, sure: bool) {
    if from != to {
        steps.insert(StepFact {
            from: Stop::file(from),
            to: Stop::file(to),
            sure,
        });
    }
}

/// The names after these words in the actions `{{ … }}`.
fn named(text: &str, words: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for action in text.split("{{").skip(1) {
        let action = action.trim_start_matches('-').trim_start();
        let rest = words.iter().find_map(|word| action.strip_prefix(word));
        let rest = rest.filter(|rest| rest.starts_with([' ', '\t', '"', '`']));
        if let Some(name) = rest.and_then(|rest| {
            let rest = rest.trim_start();
            match rest.strip_prefix('`') {
                Some(rest) => rest.split_once('`').map(|own| own.0.to_owned()),
                None => page_files::quoted(rest),
            }
        }) {
            found.push(name);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_that_a_template_gives_and_uses() {
        let text = r#"{{define "page"}}{{- template "row" . -}}{{ block "menu" . }}{{end}}
{{ templates }}{{end}}"#;
        assert_eq!(named(text, &["define", "block"]), ["page", "menu"]);
        assert_eq!(named(text, &["template", "block"]), ["row", "menu"]);
    }
}
