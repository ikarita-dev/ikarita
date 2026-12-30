use ikarita_model::Place;

use super::{Seen, methods, own_methods};
use crate::look::Look;
use crate::parse::{Call, Class, Expr, Function};

/// The most wrappers around one view.
const DEPTH: usize = 8;

/// A method, the line of the code that answers it, and the class of the view.
type Answer = (String, Place, Option<Seen>);

/// The code behind one route of Django.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum View {
    /// Each method, and the line of the code that answers it.
    Answers(Vec<Answer>),
    /// A redirect: no code answers.
    Nothing,
    /// A view that no kept file has.
    Unknown,
}

/// The methods that a base class of a framework answers.
fn of_base(base: &str) -> &'static [&'static str] {
    match base.rsplit('.').next().unwrap_or_default() {
        "TemplateView" | "ListView" | "DetailView" | "ArchiveIndexView" | "FilterView"
        | "ListAPIView" | "RetrieveAPIView" => &["GET"],
        "FormView" | "CreateView" | "UpdateView" | "DeleteView" | "ListCreateAPIView" => {
            &["GET", "POST"]
        }
        "CreateAPIView" => &["POST"],
        "DestroyAPIView" => &["DELETE"],
        "UpdateAPIView" => &["PUT", "PATCH"],
        "RetrieveUpdateAPIView" => &["GET", "PUT", "PATCH"],
        "RetrieveDestroyAPIView" => &["GET", "DELETE"],
        "RetrieveUpdateDestroyAPIView" => &["GET", "PUT", "PATCH", "DELETE"],
        _ => &[],
    }
}

/// A class of the repository and its bases, in the order of the search,
/// each with its file; and the names of the bases outside it.
pub(super) fn family<'r>(
    look: &Look<'r>,
    path: &str,
    class: &'r Class,
) -> (Vec<(String, &'r Class)>, Vec<String>) {
    let mut found: Vec<(String, &Class)> = Vec::new();
    let mut outside = Vec::new();
    let mut todo = vec![(path.to_owned(), class)];
    while let Some((path, class)) = todo.pop() {
        let known = |(to, other): &(String, &Class)| *to == path && other.name == class.name;
        if found.len() >= 16 || found.iter().any(known) {
            continue;
        }
        for base in class.bases.iter().rev() {
            match look.class(&path, base) {
                Some(next) => todo.push(next),
                None => outside.push(base.clone()),
            }
        }
        found.push((path, class));
    }
    (found, outside)
}

/// The methods that `http_method_names` of a class allows.
pub(super) fn allowed(look: &Look<'_>, family: &[(String, &Class)]) -> Option<Vec<String>> {
    family.iter().find_map(|(path, class)| {
        let field = class.fields.iter().find(|(n, _)| n == "http_method_names");
        field.map(|(_, value)| methods(look, path, value, class.line))
    })
}

fn of_class(look: &Look<'_>, path: &str, class: &Class, made: &Call) -> Vec<Answer> {
    let here = Place::line(path, class.line);
    let seen = |action: Option<&str>| {
        Some(Seen {
            class: here.clone(),
            action: action.map(str::to_owned),
        })
    };
    let (family, outside) = family(look, path, class);
    // `OrderView.as_view({"get": "list"})` of the REST framework.
    if let Some(Expr::Map(pairs)) = made.args.first() {
        return pairs
            .iter()
            .filter_map(|(verb, action)| {
                let (Expr::Text(verb), Expr::Text(action)) = (verb, action) else {
                    return None;
                };
                let method = class.methods.iter().find(|m| m.name == *action);
                let place = method.map_or(here.clone(), |m| Place::line(path, m.line));
                Some((verb.to_ascii_uppercase(), place, seen(Some(action))))
            })
            .collect();
    }
    let mut found: Vec<Answer> = Vec::new();
    for (from, class) in &family {
        for (method, line) in own_methods(class) {
            if !found.iter().any(|own| own.0 == method) {
                // A method of a base class: the file of the view answers.
                let place = if from == path {
                    Place::line(path, line)
                } else {
                    here.clone()
                };
                found.push((method, place, seen(None)));
            }
        }
    }
    for method in outside.iter().flat_map(|base| of_base(base)) {
        if !found.iter().any(|own| own.0 == *method) {
            found.push(((*method).to_owned(), here.clone(), seen(None)));
        }
    }
    if let Some(allowed) = allowed(look, &family) {
        found.retain(|own| allowed.contains(&own.0));
    }
    if found.is_empty() {
        found.push(("ANY".to_owned(), here.clone(), seen(None)));
    }
    found
}

/// The methods that the decorators of a function say.
fn of_function(look: &Look<'_>, path: &str, function: &Function) -> Vec<Answer> {
    let place = Place::line(path, function.line);
    let mut list = vec!["ANY".to_owned()];
    for decorator in &function.decorators {
        let given = decorator.args.first();
        list = match decorator.last() {
            "require_GET" | "require_safe" => vec!["GET".to_owned()],
            "require_POST" => vec!["POST".to_owned()],
            "require_http_methods" | "api_view" => {
                match given.or(decorator.of(&["http_method_names", "request_method_list"])) {
                    Some(value) => methods(look, path, value, decorator.line),
                    None => vec!["GET".to_owned()],
                }
            }
            _ => continue,
        };
    }
    let own = |method: &String| !matches!(method.as_str(), "HEAD" | "OPTIONS");
    if list.iter().any(own) {
        list.retain(own);
    }
    list.into_iter()
        .map(|method| (method, place.clone(), None))
        .collect()
}

/// A class that answers each method: a feed, or one with `__call__`.
fn object(path: &str, class: &Class) -> View {
    let place = Place::line(path, class.line);
    let seen = Seen {
        class: place.clone(),
        action: None,
    };
    View::Answers(vec![("ANY".to_owned(), place, Some(seen))])
}

/// The code of a view.
pub(super) fn view(look: &Look<'_>, path: &str, expr: &Expr, line: u32) -> View {
    view_in(look, path, expr, line, DEPTH)
}

fn view_in(look: &Look<'_>, path: &str, expr: &Expr, line: u32, left: usize) -> View {
    let Some(left) = left.checked_sub(1) else {
        return View::Unknown;
    };
    match expr {
        // `lambda request: …`: the file of the routes answers.
        Expr::Lambda => View::Answers(vec![("ANY".to_owned(), Place::line(path, line), None)]),
        Expr::Name(name) | Expr::Text(name) => {
            if let Some((to, function)) = look.function(path, name) {
                return View::Answers(of_function(look, &to, function));
            }
            if let Some((to, class)) = look.class(path, name) {
                return object(&to, class);
            }
            match look.value(path, name, line) {
                Some((to, set)) if set.value != *expr => {
                    view_in(look, &to, &set.value, set.line.saturating_sub(1), left)
                }
                _ => View::Unknown,
            }
        }
        Expr::Call(call) if call.last() == "as_view" => {
            if let Some((to, class)) = look.class(path, call.object()) {
                return View::Answers(of_class(look, &to, class, call));
            }
            match call.object().rsplit('.').next() {
                Some("RedirectView") => View::Nothing,
                Some("TemplateView") => {
                    View::Answers(vec![("GET".to_owned(), Place::line(path, line), None)])
                }
                _ => View::Unknown,
            }
        }
        Expr::Call(call) => {
            // A class with `__call__`, for example a feed: `LatestOrders()`.
            if let Some((to, class)) = look.class(path, &call.name) {
                return object(&to, class);
            }
            // A view in a wrapper: `login_required(view)`.
            let views = call.args.iter().chain(call.of(&["view_func", "view"]));
            let mut nothing = false;
            for inner in views {
                match view_in(look, path, inner, line, left) {
                    View::Unknown => {}
                    View::Nothing => nothing = true,
                    found @ View::Answers(_) => return found,
                }
            }
            if nothing {
                View::Nothing
            } else {
                View::Unknown
            }
        }
        _ => View::Unknown,
    }
}
