use ikarita_model::{NotLookedFor, Page, Place};

use crate::apps::{App, Source};
use crate::cake::delimited;
use crate::entries::{VIEW_NOT_FIXED, entry};
use crate::parse::{HOLE, PhpFile, argument};
use crate::paths::{below, file_name, in_folder};
use crate::routes::ViewName;
use crate::routes::cake::{actions, controller};

const BLADE: &str = "laravel-view";
const INERTIA: &str = "inertia-page";
const TWIG: &str = "symfony-template";
const CAKE: &str = "cakephp-template";
/// The ends of the files of a page of Inertia.
const PAGES: [&str; 6] = ["vue", "tsx", "jsx", "svelte", "ts", "js"];

/// The rules of the views of an App (31e, D578).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Laravel,
    Symfony,
    Cake,
}

/// One view that a file shows, with the line that shows it: the call, or
/// the method whose name gives the view.
pub(crate) struct Shown {
    pub page: Page,
    pub line: u32,
}

/// Finds the files of the views of one App.
pub(crate) struct Views<'a> {
    pub repo: &'a [String],
    pub app: &'a App,
    pub kind: Kind,
}

impl Views<'_> {
    fn page(&self, path: String, label: &str, pattern: &str) -> Option<Page> {
        self.repo.binary_search(&path).ok()?;
        Some(Page {
            label: label.to_owned(),
            pattern: pattern.to_owned(),
            place: Place::file(&path),
        })
    }

    /// The page of a name, when the repository has its file.
    pub(crate) fn of_name(&self, name: &ViewName) -> Option<Page> {
        let root = |folder: &str| in_folder(&self.app.folder, folder);
        match name {
            // A name with `::` is a view of a package.
            ViewName::Blade(name) if !name.contains("::") => {
                let name = name.trim_matches('/').replace('.', "/");
                [".blade.php", ".php"].iter().find_map(|end| {
                    let label = format!("{name}{end}");
                    let path = in_folder(&root("resources/views"), &label);
                    self.page(path, &label, BLADE)
                })
            }
            ViewName::Inertia(name) => ["Pages", "pages"].iter().find_map(|folder| {
                let folder = root(&format!("resources/js/{folder}"));
                PAGES.iter().find_map(|end| {
                    let label = format!("{name}.{end}");
                    self.page(in_folder(&folder, &label), &label, INERTIA)
                })
            }),
            ViewName::Twig(name) => ["templates", "app/Resources/views"]
                .iter()
                .find_map(|folder| self.page(in_folder(&root(folder), name), name, TWIG)),
            ViewName::File(path) => {
                let label = below(&root("resources/views"), path);
                self.page(path.clone(), label, BLADE)
            }
            ViewName::Blade(_) => None,
        }
    }

    /// The views that one kept file shows, and the entry of the first name
    /// that is not a fixed text.
    pub(crate) fn of_file(&self, path: &str, file: &PhpFile) -> (Vec<Shown>, Option<NotLookedFor>) {
        let mut pages = Vec::new();
        let shown = |line: u32| move |page: Page| Shown { page, line };
        let mut open = None;
        let is_controller = file_name(path).ends_with("Controller.php");
        for call in &file.views {
            let own = call.call.starts_with("$this->");
            let method = call.call.rsplit("->").next().unwrap_or_default();
            // A call that always names a view, whatever its object is.
            let sure = match self.kind {
                Kind::Laravel => !call.call.contains("->"),
                Kind::Symfony => own && is_controller && method.starts_with("render"),
                Kind::Cake => own && is_controller && method == "render",
            };
            for name in &call.names {
                if name.contains(HOLE) {
                    if sure && open.is_none() {
                        open = Some(entry(VIEW_NOT_FIXED, Some(Place::line(path, call.line))));
                    }
                    continue;
                }
                let view = match self.kind {
                    Kind::Laravel if call.call == "Inertia::render" => {
                        ViewName::Inertia(name.clone())
                    }
                    Kind::Laravel if sure || matches!(method, "view" | "markdown" | "text") => {
                        ViewName::Blade(name.clone())
                    }
                    Kind::Symfony => ViewName::Twig(name.clone()),
                    Kind::Cake if matches!(method, "render" | "setTemplate") => {
                        pages.extend(self.cake(path, name).into_iter().map(shown(call.line)));
                        continue;
                    }
                    Kind::Laravel | Kind::Cake => continue,
                };
                pages.extend(self.of_name(&view).map(shown(call.line)));
            }
        }
        for decl in &file.decls {
            if self.kind == Kind::Symfony {
                let templates = decl
                    .attributes
                    .iter()
                    .filter(|a| a.name.ends_with("\\Template"));
                pages.extend(templates.filter_map(|attribute| {
                    let name = argument(&attribute.args, 0, "template")?.text()?;
                    let page = self.of_name(&ViewName::Twig(name.to_owned()))?;
                    Some(shown(attribute.line)(page))
                }));
            }
            if self.kind == Kind::Cake && controller(decl).is_some() {
                for (action, line) in actions(decl) {
                    let found = self.cake(path, &delimited(action, '_'));
                    pages.extend(found.into_iter().map(shown(line)));
                }
            }
        }
        (pages, open)
    }

    /// The template of a controller or of a mailer of CakePHP: its folder has
    /// the name of the class, with the folder of the prefix.
    fn cake(&self, path: &str, name: &str) -> Vec<Page> {
        let (base, class) = match path.rsplit_once("src/Controller/") {
            Some((base, class)) => (base, class.trim_end_matches("Controller.php")),
            None => match path.rsplit_once("src/Mailer/") {
                Some((base, _)) => (base, ""),
                None => return Vec::new(),
            },
        };
        let mut found = Vec::new();
        for (root, end, email) in [
            ("templates", "php", "email"),
            ("src/Template", "ctp", "Email"),
        ] {
            let labels = if let Some(whole) = name.strip_prefix('/') {
                vec![format!("{whole}.{end}")]
            } else if class.is_empty() {
                ["html", "text"]
                    .map(|kind| format!("{email}/{kind}/{name}.{end}"))
                    .to_vec()
            } else {
                vec![format!("{class}/{name}.{end}")]
            };
            for label in labels {
                found.extend(self.page(format!("{base}{root}/{label}"), &label, CAKE));
            }
        }
        found
    }
}

/// The rules of an App by its framework; `None` for plain PHP.
pub(crate) fn kind(app: &App, for_laravel: bool, for_cake: bool) -> Option<Kind> {
    match app.source {
        Source::Laravel => Some(Kind::Laravel),
        Source::Symfony => Some(Kind::Symfony),
        Source::Cake => Some(Kind::Cake),
        Source::Package if for_laravel => Some(Kind::Laravel),
        _ if for_cake => Some(Kind::Cake),
        Source::Package => Some(Kind::Symfony),
        Source::Plain => None,
    }
}

#[cfg(test)]
mod tests;
