use std::collections::BTreeSet;

use crate::child::PhpFiles;
use crate::parse::{Decl, Method};
use crate::paths::file_name;

/// The public methods of a controller of CakePHP that are no action.
const NO_ACTION: [&str; 9] = [
    "initialize",
    "beforeFilter",
    "beforeRender",
    "beforeRedirect",
    "afterFilter",
    "isAuthorized",
    "viewClasses",
    "implementedEvents",
    "startupProcess",
];

/// One action, with the line of its method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Action {
    pub name: String,
    pub line: u32,
}

/// One controller of the kept files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Controller {
    /// Its namespace with a `\` at the end: `App\Controller\Admin\`.
    pub folder: String,
    /// Its name without `Controller`.
    pub name: String,
    pub actions: Vec<Action>,
    /// Its file and its line.
    pub path: String,
    pub line: u32,
    /// True for a controller with no action of its own that is the base of
    /// another one, and for the controller of the error pages: CakePHP calls
    /// it with no route. Also for a class in the file of another one:
    /// CakePHP does not find it.
    pub needs_none: bool,
}

impl Controller {
    pub(super) fn class(&self) -> String {
        format!("{}{}Controller", self.folder, self.name)
    }
}

/// The actions that a controller declares itself.
pub(crate) fn actions(decl: &Decl) -> impl Iterator<Item = (&str, u32)> {
    action_methods(decl).map(|method| (method.name.as_str(), method.line))
}

fn action_methods(decl: &Decl) -> impl Iterator<Item = &Method> {
    decl.methods.iter().filter(|method| {
        let name = method.name.as_str();
        method.public && !name.starts_with('_') && !NO_ACTION.contains(&name)
    })
}

/// The namespace and the name of a class that is a controller with routes: a
/// base controller has none.
pub(crate) fn controller(decl: &Decl) -> Option<(&str, &str)> {
    let at = decl.name.rfind('\\')? + 1;
    let (folder, name) = decl.name.split_at(at);
    let name = name.strip_suffix("Controller")?;
    let is_one = folder.contains("\\Controller\\") && !matches!(name, "" | "App");
    (is_one && !decl.is_abstract).then_some((folder, name))
}

pub(super) fn find(mine: &[&str], files: &PhpFiles) -> Vec<Controller> {
    let decls = || {
        mine.iter()
            .filter_map(|path| Some((*path, files.code(path)?)))
            .flat_map(|(path, file)| file.decls.iter().map(move |decl| (path, decl)))
    };
    let bases: BTreeSet<&str> = decls()
        .flat_map(|(_, decl)| &decl.extends)
        .map(String::as_str)
        .collect();
    let mut found: Vec<Controller> = decls()
        .filter_map(|(path, decl)| {
            let (folder, name) = controller(decl)?;
            let actions: Vec<Action> = action_methods(decl)
                .map(|method| Action {
                    name: method.name.clone(),
                    line: method.line,
                })
                .collect();
            let is_own = file_name(path).strip_suffix("Controller.php") == Some(name);
            let is_base = actions.is_empty() && bases.contains(decl.name.as_str());
            Some(Controller {
                folder: folder.to_owned(),
                name: name.to_owned(),
                actions,
                path: path.to_owned(),
                line: decl.line,
                needs_none: is_base || name == "Error" || !is_own,
            })
        })
        .collect();
    found.sort_by(|a, b| (&a.folder, &a.name).cmp(&(&b.folder, &b.name)));
    found
}
