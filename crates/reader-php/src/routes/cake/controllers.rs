use crate::child::PhpFiles;
use crate::parse::Decl;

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

/// One controller of the kept files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Controller {
    /// Its namespace with a `\` at the end: `App\Controller\Admin\`.
    pub folder: String,
    /// Its name without `Controller`.
    pub name: String,
    pub actions: Vec<String>,
}

/// The actions that a controller declares itself.
pub(crate) fn actions(decl: &Decl) -> impl Iterator<Item = &str> {
    decl.methods
        .iter()
        .filter(|method| method.public)
        .map(|method| method.name.as_str())
        .filter(|name| !name.starts_with('_') && !NO_ACTION.contains(name))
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
    let mut found: Vec<Controller> = mine
        .iter()
        .filter_map(|path| files.code(path))
        .flat_map(|file| &file.decls)
        .filter_map(|decl| {
            let (folder, name) = controller(decl)?;
            Some(Controller {
                folder: folder.to_owned(),
                name: name.to_owned(),
                actions: actions(decl).map(str::to_owned).collect(),
            })
        })
        .collect();
    found.sort_by(|a, b| (&a.folder, &a.name).cmp(&(&b.folder, &b.name)));
    found
}
