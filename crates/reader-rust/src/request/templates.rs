//! The template files of askama and what they name (33d, "The templates
//! and the scripts"): other templates, and the scripts and the styles of a
//! static folder.

use std::collections::{BTreeSet, HashMap};

use ikarita_model::page_files::{self, joined, quoted};
use ikarita_model::{ReadFact, ServedFact, StepFact, Stop, is_browser_file};
use toml_edit::Document;

use super::Files;

/// The template folders of the crates, and what each template passes.
pub(super) struct Templates<'a> {
    files: &'a Files<'a>,
    served: &'a [ServedFact],
    /// The scripts and the styles that the code names by a fixed path.
    named: Vec<&'a str>,
    /// The template folders of each crate folder.
    folders: HashMap<String, Vec<String>>,
}

/// The words of a tag that name another template.
const NAMES: [&str; 3] = ["extends", "include", "import"];

impl<'a> Templates<'a> {
    pub(super) fn new(
        files: &'a Files<'a>,
        served: &'a [ServedFact],
        reads: &'a [ReadFact],
    ) -> Self {
        let paths: BTreeSet<&str> = reads.iter().map(|read| read.path.as_str()).collect();
        Templates {
            files,
            served,
            named: paths
                .into_iter()
                .filter(|path| is_browser_file(path))
                .collect(),
            folders: HashMap::new(),
        }
    }

    /// The file of a template of a crate.
    pub(super) fn file(&mut self, krate: &str, path: &str) -> Option<String> {
        let files = self.files;
        let folders = self
            .folders
            .entry(krate.to_owned())
            .or_insert_with(|| folders_of(files, krate));
        let mut full = folders.iter().filter_map(|folder| joined(folder, path));
        full.find(|full| files.set.contains(full))
    }

    /// The steps from the templates to what they name, at each depth.
    pub(super) fn steps(
        &mut self,
        shown: BTreeSet<(String, String)>,
        steps: &mut BTreeSet<StepFact>,
    ) {
        let mut front: Vec<(String, String)> = shown.into_iter().collect();
        let mut done = BTreeSet::new();
        while let Some((krate, path)) = front.pop() {
            if !done.insert((krate.clone(), path.clone())) {
                continue;
            }
            let Some(text) = (self.files.read)(&path) else {
                continue;
            };
            for (name, sure) in named(&text) {
                // A path of a template starts at the template folder, or
                // beside the template.
                let beside = || {
                    let full = joined(ikarita_model::repo_path::folder_of(&path), &name)?;
                    self.files.set.contains(&full).then_some(full)
                };
                let beside = beside();
                if let Some(to) = self.file(&krate, &name).or(beside) {
                    add(steps, &path, &to, sure);
                    front.push((krate.clone(), to));
                }
            }
            for name in page_files::named(&text) {
                if let Some(to) = self.named_file(&name) {
                    add(steps, &path, to, false);
                }
            }
            for address in page_files::addresses(&text) {
                if let Some((to, sure)) =
                    page_files::file(&address, &[&krate, ""], self.served, &|path| {
                        self.files.set.contains(path)
                    })
                {
                    add(steps, &path, &to, sure);
                }
            }
        }
    }

    /// The one script or style of the code with this name: the call that
    /// gives its address runs only with the template, so it is not sure.
    fn named_file(&self, name: &str) -> Option<&'a str> {
        let is_it = |path: &&&str| {
            path.strip_suffix(name)
                .is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
        };
        let mut found = self.named.iter().filter(is_it);
        found.next().filter(|_| found.next().is_none()).copied()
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

/// The template folders of a crate: `templates`, or the `dirs` of its
/// `askama.toml`.
fn folders_of(files: &Files<'_>, krate: &str) -> Vec<String> {
    let settings = joined(krate, "askama.toml");
    let settings = settings.filter(|path| files.set.contains(path));
    let dirs = settings
        .and_then(|path| (files.read)(&path))
        .and_then(|text| {
            let document = Document::parse(text).ok()?;
            let dirs = document.get("general")?.get("dirs")?.as_array()?;
            let dirs = dirs.iter().filter_map(|dir| dir.as_str());
            Some(dirs.map(str::to_owned).collect::<Vec<_>>())
        });
    let dirs = dirs.unwrap_or_else(|| vec!["templates".to_owned()]);
    let full = dirs.iter().filter_map(|dir| joined(krate, dir));
    full.collect()
}

/// The names of other templates in the tags `{% … %}`. A template inside a
/// `{% match %}` is one of several, so it is not sure.
fn named(text: &str) -> Vec<(String, bool)> {
    let mut names = Vec::new();
    let mut choices = 0_usize;
    for tag in text.split("{%").skip(1) {
        let tag = tag.split("%}").next().unwrap_or_default();
        let tag = tag.trim_start_matches(['-', '+', '~']).trim_start();
        match tag.split(|c: char| !c.is_alphabetic()).next() {
            Some("match") => choices += 1,
            Some("endmatch") => choices = choices.saturating_sub(1),
            _ => {}
        }
        let rest = NAMES.iter().find_map(|name| tag.strip_prefix(name));
        if let Some(rest) = rest.filter(|rest| rest.starts_with([' ', '"', '\n', '\t'])) {
            names.extend(quoted(rest.trim_start()).map(|name| (name, choices == 0)));
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_templates_that_a_template_names() {
        let text = r#"{% extends "base.html" %}{%- include 'parts/row.html' -%}
{% if included %}{% endif %}
{% match kind %}{% when "one" %}{% include "one.html" %}{% endmatch %}{% include "all.html" %}
<script defer src="/static/app.js?v={{ version }}"></script>
<script data-src="/no.js"></script><link rel="stylesheet" href='/static/a.css'>
<script src="{{ url }}"></script><script type="module" src="{{ self.asset("own.js") }}"></script>
<link rel="icon" href="{{ asset("icon.svg") }}"><script src='{{ pick("a.js", "b.js") }}'></script><script>let src = "/x.js";</script>"#;
        let names = named(text);
        let names: Vec<(&str, bool)> = names
            .iter()
            .map(|(name, sure)| (name.as_str(), *sure))
            .collect();
        assert_eq!(
            names,
            [
                ("base.html", true),
                ("parts/row.html", true),
                ("one.html", false),
                ("all.html", true)
            ]
        );
    }
}
