use std::collections::BTreeSet;

use ikarita_model::{NotLookedFor, Page, Place};

use crate::entries::{VIEW_NOT_FIXED, entry};
use crate::look::Look;
use crate::parse::{Call, Class, Expr, HOLE, PyFile};
use crate::paths::{
    Repo, at_or_below, file_name, folder_of, folders_below, in_folder, join, upward,
};
use crate::routes::web::{Kind, kind};
use crate::statics::place;

mod streamlit;

const DJANGO: &str = "django-template";
const FLASK: &str = "flask-template";
const FASTAPI: &str = "fastapi-template";

/// The folders of the templates of one App (32f, D632).
pub(crate) struct Pages<'l, 'r> {
    look: &'l Look<'r>,
    repo: &'l Repo<'r>,
    app: &'l str,
    django: Vec<String>,
    flask: Vec<String>,
}

/// What one file shows.
#[derive(Default)]
pub(crate) struct Shows {
    /// Each page, with the file that owns it.
    pub pages: Vec<(String, Page)>,
    /// The entry of the first name that is not a fixed text.
    pub open: Option<NotLookedFor>,
}

impl<'l, 'r> Pages<'l, 'r> {
    pub(crate) fn new(look: &'l Look<'r>, repo: &'l Repo<'r>, at: usize, kept: &[&str]) -> Self {
        let app = &look.run.apps.list[at].folder;
        // Django looks in `DIRS` first, then in each of its apps.
        let mut django: Vec<String> = Vec::new();
        let mut flask: Vec<String> = Vec::new();
        for path in kept {
            let Some(file) = look.file(path) else {
                continue;
            };
            let dirs = file.settings.iter().filter(|s| s.name == "TEMPLATES");
            let dirs = dirs.flat_map(|setting| &setting.paths);
            django.extend(dirs.filter_map(|dir| place(dir, path, app)));
            for set in &file.web.sets {
                if let Expr::Call(call) = &set.value
                    && let Some(found @ (Kind::Flask | Kind::Blueprint)) = kind(look, path, call)
                {
                    let given = call.of(&["template_folder"]);
                    let given = given.map(|value| look.text(path, value, set.line));
                    let name = given.filter(|name| !name.contains(HOLE));
                    if name.is_some() || found == Kind::Flask {
                        let name = name.as_deref().unwrap_or("templates");
                        flask.extend(join(folder_of(path), name));
                    }
                }
            }
        }
        let apps: BTreeSet<String> = repo
            .files
            .iter()
            .filter(|path| {
                path.contains("/templates/")
                    || path.contains("/jinja2/")
                    || path.starts_with("templates/")
            })
            .filter(|path| look.run.apps.owner(path) == Some(at))
            .flat_map(|path| {
                let folders = folders_below(app, path);
                let mut current = app.clone();
                let mut found = Vec::new();
                for name in folders {
                    current = in_folder(&current, name);
                    if matches!(name, "templates" | "jinja2") {
                        found.push(current.clone());
                    }
                }
                found
            })
            .collect();
        django.extend(apps);
        Pages {
            look,
            repo,
            app,
            django,
            flask,
        }
    }

    /// The page of a template in the first folder that has it.
    fn find(&self, folders: &[String], name: &str, pattern: &str) -> Option<Page> {
        folders.iter().find_map(|folder| {
            let path = join(folder, name)?;
            self.repo.has(&path).then(|| Page {
                label: name.to_owned(),
                pattern: pattern.to_owned(),
                place: Place::file(&path),
            })
        })
    }

    /// The pages of one kept file.
    pub(crate) fn of_file(&self, path: &str, file: &PyFile) -> Shows {
        let own = |page: Page| (path.to_owned(), page);
        let mut shows = Shows {
            pages: streamlit::pages(self.look, self.repo, path, file),
            open: None,
        };
        for shown in &file.web.shown {
            let last = shown.by.rsplit('.').next().unwrap_or_default();
            let (pattern, folders) = if shown.by.starts_with("django.") {
                (DJANGO, self.django.clone())
            } else if last == "render_template" && shown.by.starts_with("flask.") {
                (FLASK, self.flask.clone())
            } else if last == "TemplateResponse" {
                match self.jinja(path, &shown.by, shown.line) {
                    Some(folders) => (FASTAPI, folders),
                    None => continue,
                }
            } else {
                continue;
            };
            let names: Vec<String> = shown
                .names
                .iter()
                .flat_map(Expr::items)
                .map(|name| self.look.text(path, name, shown.line))
                .collect();
            let fixed: Vec<&String> = names.iter().filter(|name| !name.contains(HOLE)).collect();
            if fixed.is_empty() && shows.open.is_none() {
                let place = Place::line(path, shown.line);
                shows.open = Some(entry(VIEW_NOT_FIXED, Some(place)));
            }
            // Of a list of names, the first that has a file.
            let found = fixed
                .iter()
                .find_map(|name| self.find(&folders, name, pattern));
            shows.pages.extend(found.map(own));
        }
        for class in &file.classes {
            shows.pages.extend(self.of_class(path, class).map(own));
        }
        for set in file.web.sets.iter().filter(|s| s.name == "urlpatterns") {
            let pages = self.of_routes(path, &set.value);
            shows.pages.extend(pages.into_iter().map(own));
        }
        shows
    }

    /// The folders of `templates` of `templates.TemplateResponse`; `None`
    /// when the object is no `Jinja2Templates`. The folder of the code is
    /// from the folder where the server starts, so each folder above the
    /// file can be it.
    fn jinja(&self, path: &str, by: &str, line: u32) -> Option<Vec<String>> {
        let object = by.rsplit_once('.')?.0;
        let is = |_: &str, call: &Call| call.last() == "Jinja2Templates";
        let found = self
            .look
            .objects(path, &Expr::Name(object.to_owned()), line, &is);
        let object = found.first()?;
        let maker = self.look.maker(object)?;
        let given = maker.at(0, &["directory"]);
        let given = given.map(|value| self.look.text(&object.path, value, object.line));
        let name = given.filter(|name| !name.contains(HOLE) && !name.starts_with('/'));
        let name = name.as_deref().unwrap_or("templates");
        let from = folder_of(&object.path);
        let above = upward(from).take_while(|folder| at_or_below(self.app, folder));
        Some(above.filter_map(|folder| join(folder, name)).collect())
    }

    /// `template_name` of a class of Django, else the name that a generic
    /// view gives.
    fn of_class(&self, path: &str, class: &Class) -> Option<Page> {
        let field = |name: &str| {
            let field = class.fields.iter().find(|(field, _)| field == name);
            field.map(|(_, value)| value)
        };
        if let Some(value) = field("template_name") {
            let name = self.look.text(path, value, class.line);
            return self.find(&self.django, &name, DJANGO);
        }
        let Some(Expr::Name(model)) = field("model") else {
            return None;
        };
        let end = class.bases.iter().find_map(|base| {
            Some(match base.rsplit('.').next()? {
                "ListView" => "_list",
                "DetailView" => "_detail",
                "CreateView" | "UpdateView" => "_form",
                "DeleteView" => "_confirm_delete",
                _ => return None,
            })
        })?;
        let (to, model) = self.look.class(path, model)?;
        // The app of the model: the folder of `models.py` or of `models/`.
        let folder = match folder_of(&to) {
            folder if file_name(folder) == "models" => folder_of(folder),
            folder => folder,
        };
        let name = model.name.to_lowercase();
        let name = format!("{}/{name}{end}.html", file_name(folder));
        self.find(&self.django, &name, DJANGO)
    }

    /// `TemplateView.as_view(template_name="about.html")` in the routes.
    fn of_routes(&self, path: &str, expr: &Expr) -> Vec<Page> {
        let mut pages = Vec::new();
        let mut todo = vec![expr];
        while let Some(expr) = todo.pop() {
            match expr {
                Expr::List(items) | Expr::Join(items) | Expr::Either(items) => {
                    todo.extend(items);
                }
                Expr::Star(inner) => todo.push(inner),
                Expr::Call(call) => {
                    if call.last() == "as_view"
                        && let Some(name) = call.of(&["template_name"])
                    {
                        let name = self.look.text(path, name, call.line);
                        pages.extend(self.find(&self.django, &name, DJANGO));
                    }
                    todo.extend(&call.args);
                }
                _ => {}
            }
        }
        pages
    }
}

#[cfg(test)]
mod tests;
