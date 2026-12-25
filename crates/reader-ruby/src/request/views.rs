//! The views of a Rails app by their names (33f): a name of Rails has no
//! format and no handler, and a relative one is looked for in the folder of
//! the controller, then in the folders of the classes above it.

use std::collections::BTreeMap;

use super::{is_view, views_of};
use crate::apps::App;
use crate::child::RbFiles;
use crate::index::{Index, underscore};
use crate::parse::{RbFile, ShownKind};
use crate::paths::{at_or_below, below, in_folder};

/// The most classes above a class that count.
const ABOVE: usize = 16;

/// One class with a folder of views: a controller or a mailer.
pub(super) struct Level<'f> {
    /// Its folder of views: `admin/bikes`.
    pub prefix: String,
    /// Its file; `None` for a class of a gem.
    pub file: Option<&'f RbFile>,
}

/// The views of one App.
pub(crate) struct Views<'a> {
    pub root: String,
    /// The views of each name with no format, the ones of HTML first.
    names: BTreeMap<String, Vec<&'a str>>,
}

/// The format of a view: `html` of `show.html.erb`, no text of `show.erb`.
pub(super) fn format(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let rest = name.split_once('.').map_or("", |(_, rest)| rest);
    let format = rest.rsplit_once('.').map_or("", |(format, _)| format);
    format.split(['+', '.']).next().unwrap_or(format)
}

/// The views that Rails shows in a page of a format: the ones of the format,
/// else the ones of HTML, as a stream does. With none of the two, all.
pub(super) fn in_format<'v, 'a>(views: &'v [&'a str], wanted: &str) -> Vec<&'a str> {
    let is_html = |own: &str| matches!(own, "html" | "");
    let of = |wanted: &str| -> Vec<&'a str> {
        let same = |path: &&&str| {
            let own = format(path);
            own.is_empty() || own == wanted || (is_html(own) && is_html(wanted))
        };
        views.iter().filter(same).copied().collect()
    };
    [of(wanted), of("html"), views.to_vec()]
        .into_iter()
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

impl<'a> Views<'a> {
    pub(crate) fn new(repo: &'a [String], app: &App) -> Self {
        let root = views_of(app);
        let mut names: BTreeMap<String, Vec<&'a str>> = BTreeMap::new();
        let start = repo.partition_point(|path| path.as_str() < root.as_str());
        let views = repo[start..].iter().take_while(|p| p.starts_with(&root));
        for path in views.filter(|path| is_view(app, path)) {
            let label = below(&root, path);
            let name = label.rfind('/').map_or(0, |at| at + 1);
            let end = label[name..].find('.').map_or(label.len(), |at| name + at);
            names.entry(label[..end].to_owned()).or_default().push(path);
        }
        for views in names.values_mut() {
            views.sort_by_key(|path| (!matches!(format(path), "html" | ""), *path));
        }
        Views { root, names }
    }

    /// The path of a view in the folder of the views.
    pub(crate) fn label<'p>(&self, path: &'p str) -> &'p str {
        below(&self.root, path)
    }

    /// The views of a name with its folder, with no `_` of a partial.
    pub(super) fn named(&self, name: &str) -> &[&'a str] {
        self.names.get(name).map_or(&[], Vec::as_slice)
    }

    /// The views of a name that the code writes, from the folders of the
    /// levels.
    pub(super) fn of(&self, kind: ShownKind, name: &str, folders: &[&str]) -> &[&'a str] {
        let name = name.trim_start_matches('/');
        let (folder, own) = match name.rsplit_once('/') {
            Some((folder, own)) => (Some(folder), own),
            None => (None, name),
        };
        // `show.html` names the format too.
        let own = own.split('.').next().unwrap_or(own);
        let sign = if kind == ShownKind::Partial { "_" } else { "" };
        let given = folder.as_ref().map(std::slice::from_ref);
        given
            .unwrap_or(folders)
            .iter()
            .map(|folder| self.named(&format!("{folder}/{sign}{own}")))
            .find(|found| !found.is_empty())
            .unwrap_or(&[])
    }
}

/// The folder of the views of a file of code: `admin/bikes` of
/// `app/controllers/admin/bikes_controller.rb`.
pub(super) fn prefix(app: &App, path: &str) -> Option<String> {
    let controllers = in_folder(&app.folder, "app/controllers");
    let mailers = in_folder(&app.folder, "app/mailers");
    let (root, end) = if at_or_below(&controllers, path) {
        (controllers, "_controller.rb")
    } else if at_or_below(&mailers, path) {
        (mailers, ".rb")
    } else {
        return None;
    };
    below(&root, path).strip_suffix(end).map(str::to_owned)
}

/// The class of a file and the classes above it, each with its folder of
/// views. A class of a gem (`Devise::SessionsController`) gives its folder
/// and ends the list.
pub(super) fn levels<'f>(
    app: &App,
    index: &Index,
    files: &'f RbFiles,
    path: &str,
) -> Vec<Level<'f>> {
    let mut levels: Vec<Level<'f>> = Vec::new();
    let mut own = path.to_owned();
    while levels.len() < ABOVE {
        let (Some(prefix), Some(file)) = (prefix(app, &own), files.code(&own)) else {
            break;
        };
        if levels.iter().any(|level| level.prefix == prefix) {
            break;
        }
        levels.push(Level {
            prefix,
            file: Some(file),
        });
        let decl = file.decls.iter().find(|decl| decl.superclass.is_some());
        let Some((decl, above)) = decl.and_then(|decl| Some((decl, decl.superclass.as_ref()?)))
        else {
            break;
        };
        let mut nesting = Vec::new();
        let mut outer = decl.name.as_str();
        while let Some((up, _)) = outer.rsplit_once("::") {
            nesting.push(up.to_owned());
            outer = up;
        }
        match index.resolve(above, &nesting) {
            Some(up) => up.clone_into(&mut own),
            None => {
                let name = above.trim_start_matches("::").strip_suffix("Controller");
                levels.extend(name.map(|name| {
                    let pieces: Vec<String> = name.split("::").map(underscore).collect();
                    Level {
                        prefix: pieces.join("/"),
                        file: None,
                    }
                }));
                break;
            }
        }
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::{format, in_format};

    #[test]
    fn the_format_of_a_view_is_between_its_name_and_its_handler() {
        for (path, expected) in [
            ("a/show.html.erb", "html"),
            ("a/show.html+phone.erb", "html"),
            ("a/show.turbo_stream.erb", "turbo_stream"),
            ("a/show.erb", ""),
            ("a.b/show", ""),
        ] {
            assert_eq!(format(path), expected, "{path}");
        }
    }

    #[test]
    fn a_page_shows_the_partial_of_its_format() {
        let all = ["a/_x.html.erb", "a/_x.json.jbuilder"];
        assert_eq!(in_format(&all, "html"), [all[0]]);
        assert_eq!(in_format(&all, "json"), [all[1]]);
        assert_eq!(in_format(&all, "turbo_stream"), [all[0]]);
        assert_eq!(in_format(&all[1..], "html"), [all[1]]);
        assert_eq!(in_format(&["a/_x.erb", all[0]], "json"), ["a/_x.erb"]);
    }
}
