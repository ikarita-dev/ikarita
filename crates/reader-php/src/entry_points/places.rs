//! The place of the method that answers a route, and the page that it shows (31e, 33a).

use ikarita_model::Place;

use crate::child::PhpFiles;
use crate::views::Shown;

/// The line of a method of a class, else of the class (31e, D576).
pub(super) fn place_of(files: &PhpFiles, path: &str, class: &str, method: Option<&str>) -> Place {
    let decls = files.code(path).map_or(&[][..], |file| &file.decls);
    let decl = decls
        .iter()
        .find(|decl| decl.name.eq_ignore_ascii_case(class))
        .or_else(|| decls.first());
    let Some(decl) = decl else {
        return Place::file(path);
    };
    let method = method.unwrap_or("__invoke");
    let line = decl
        .methods
        .iter()
        .find(|known| known.name.eq_ignore_ascii_case(method))
        .map_or(decl.line, |known| known.line);
    Place::line(path, line)
}

/// The page that a route shows (33a, "The routes"): the first view inside its
/// method. A view that the method calls wins over the one of its name.
pub(super) fn page_of(
    files: &PhpFiles,
    path: &str,
    class: &str,
    method: Option<&str>,
    shown: &[Shown],
) -> Option<String> {
    let decls = &files.code(path)?.decls;
    let decl = decls
        .iter()
        .find(|decl| decl.name.eq_ignore_ascii_case(class))
        .or_else(|| decls.first())?;
    let method = method.unwrap_or("__invoke");
    let start = decl
        .methods
        .iter()
        .find(|known| known.name.eq_ignore_ascii_case(method))?
        .line;
    let lines = decls.iter().flat_map(|decl| {
        decl.methods
            .iter()
            .map(|method| method.line)
            .chain([decl.line])
    });
    let end = lines.filter(|line| *line > start).min().unwrap_or(u32::MAX);
    let mut own: Vec<&Shown> = shown
        .iter()
        .filter(|shown| (start..end).contains(&shown.line))
        .collect();
    own.sort_by_key(|shown| (shown.line == start, shown.line));
    own.first().map(|shown| shown.page.label.clone())
}
