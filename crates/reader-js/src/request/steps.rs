//! The steps of a request from an address to each file that it uses (33g, "The addresses to check"): the page or the function that answers, the code around a page, the code before the routes, and each name that the code takes from another file.

use std::collections::BTreeSet;

use ikarita_model::{Interface, NotFollowed, Place, RouteStart, StableName, StepFact, Stop};

use crate::child::Read;
use crate::kinds::JS_FILE;
use crate::paths::{file_name, folder_of, in_folder};
use crate::run::Run;

mod names;

use names::Code;

/// What the list can miss, for a person who reads it.
const LIMITS: &str = "An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.";

/// The code around each page below its folder.
const AROUND: [&str; 3] = ["layout", "template", "loading"];
/// The code that shows in the place of a page, only sometimes.
const INSTEAD: [&str; 4] = ["error", "not-found", "default", "global-error"];
const ENDS: [&str; 4] = ["tsx", "ts", "jsx", "js"];

/// The code that calls an address of the App.
pub(super) struct Asked {
    pub from: String,
    pub line: u32,
    pub to: String,
    pub exact: bool,
    /// The name that the code calls: `post`.
    pub name: String,
}

/// One address: the file, its method (none for a page) and the path.
struct Address {
    owner: StableName,
    label: String,
    path: String,
    method: Option<String>,
}

impl<'r> Code<'r> {
    /// The first file of a folder with a name of the framework.
    fn named(&self, folder: &str, name: &str) -> Option<&'r str> {
        ENDS.iter().find_map(|end| {
            let path = in_folder(folder, &format!("{name}.{end}"));
            self.files.get_key_value(path.as_str()).map(|(own, _)| *own)
        })
    }

    /// The code around a page: of its folder and of each folder above it.
    fn around(&self, page: &str, root: &str) -> Vec<(Stop, bool)> {
        let mut found = Vec::new();
        let mut push = |own: Option<&str>, sure: bool| {
            found.extend(
                own.filter(|own| *own != page)
                    .map(|own| (Stop::file(own), sure)),
            );
        };
        if file_name(root) == "pages" {
            for name in ["_app", "_document"] {
                push(self.named(root, name), true);
            }
            for name in ["_error", "404", "500"] {
                push(self.named(root, name), false);
            }
            return found;
        }
        let mut at = folder_of(page);
        loop {
            for name in AROUND {
                push(self.named(at, name), true);
            }
            for name in INSTEAD {
                push(self.named(at, name), false);
            }
            if at == root || at == "." || at.is_empty() {
                return found;
            }
            at = folder_of(at);
        }
    }
}

/// The addresses of the files below the folders of the routes.
fn addresses(facts: &ikarita_model::Facts, in_routes: &dyn Fn(&str) -> bool) -> Vec<Address> {
    let mut all = Vec::new();
    for part in &facts.parts {
        let is_file = part.kind.as_str() == JS_FILE.value;
        if !is_file || !in_routes(part.name.key()) {
            continue;
        }
        let mut push = |label: &str, path: &str, method: Option<&str>| {
            all.push(Address {
                owner: part.name.clone(),
                label: label.to_owned(),
                path: path.to_owned(),
                method: method.map(str::to_owned),
            });
        };
        for page in &part.pages {
            push(&page.label, &page.label, None);
        }
        let rest = part.entry_points.iter();
        for entry in rest.filter(|own| own.interface == Interface::Rest) {
            if let Some((method, path)) = entry.label.split_once(' ') {
                push(&entry.label, path, Some(method));
            }
        }
    }
    all
}

/// Adds the steps of one App.
pub(super) fn add(
    run: &Run,
    kept: &BTreeSet<String>,
    app: &StableName,
    folder: &str,
    roots: &[String],
    asked: &[Asked],
    facts: &mut ikarita_model::Facts,
) {
    let files = kept.iter().filter_map(|path| match run.reads.get(path) {
        Some(Read::File { file, .. }) => Some((path.as_str(), &**file)),
        _ => None,
    });
    let code = Code {
        run,
        files: files.collect(),
    };
    let mut steps: BTreeSet<(Stop, Stop, bool)> = BTreeSet::new();
    let mut push = |from: Stop, to: Stop, sure: bool| {
        if from != to {
            steps.insert((from, to, sure));
        }
    };
    for (path, file) in &code.files {
        code.steps(path, file, &mut push);
    }
    for own in asked {
        for (to, sure) in code.answers(own) {
            push(code.at_line(&own.from, own.line), to, sure);
        }
    }
    let root_of = |path: &str| {
        let own = roots
            .iter()
            .find(|root| crate::paths::at_or_below(root, path));
        own.map(String::as_str)
    };
    let before = super::BEFORE.iter().find_map(|name| {
        let own = code.named(folder, name)?;
        Some((own, code.files.get(own)?))
    });
    let mut starts = Vec::new();
    for own in addresses(facts, &|path| root_of(path).is_some()) {
        let path = own.owner.key();
        let Some((path, _)) = code.files.get_key_value(path) else {
            continue;
        };
        // The address is no code of the file: a page that another file takes
        // does not bring its layouts with it.
        let from = Stop::member(path, &own.label);
        let answer = own
            .method
            .as_ref()
            .map_or_else(Vec::new, |own| code.find(path, own));
        if answer.is_empty() {
            push(from.clone(), Stop::file(path), true);
        }
        for to in answer {
            push(from.clone(), to, true);
        }
        if own.method.is_none() {
            for (to, sure) in code.around(path, root_of(path).unwrap_or(folder)) {
                push(from.clone(), to, sure);
            }
        }
        if let Some((before, file)) = before
            && let Some(sure) = super::matcher::runs_for(file, &own.path)
        {
            push(from.clone(), Stop::file(before), sure);
        }
        starts.push(RouteStart {
            owner: own.owner.clone(),
            label: own.label.clone(),
            place: Place::file(path),
            way_in: (*path).to_owned(),
            to: Some(from),
            through: Vec::new(),
        });
    }
    let all = steps.into_iter();
    facts
        .steps
        .extend(all.map(|(from, to, sure)| StepFact { from, to, sure }));
    facts.starts.extend(starts);
    facts.not_followed.push(NotFollowed {
        app: app.clone(),
        ending: String::new(),
        text: LIMITS.to_owned(),
    });
}
