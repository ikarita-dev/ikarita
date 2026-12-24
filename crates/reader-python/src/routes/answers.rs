use ikarita_model::Place;

use super::web::Kind;
use super::{methods, own_methods};
use crate::look::Look;
use crate::parse::{Act, Call, Expr};

/// A method, and the line of the code that answers it.
pub(crate) type Answer = (String, Place);

/// The methods of one route, each with the line of its code; nothing when no
/// file of the repository has the code.
pub(crate) fn answers(look: &Look<'_>, path: &str, act: &Act, kind: Kind) -> Vec<Answer> {
    let call = &act.call;
    let given = call.of(&["methods"]);
    let given = given.map(|value| {
        let mut list = methods(look, path, value, call.line);
        // `HEAD` and `OPTIONS` are answers of Flask itself (32f).
        let own = |method: &String| !matches!(method.as_str(), "HEAD" | "OPTIONS");
        if matches!(kind, Kind::Flask | Kind::Blueprint) && list.iter().any(own) {
            list.retain(own);
        }
        list
    });
    let given = given.unwrap_or_else(|| match call.last() {
        "websocket" | "add_api_websocket_route" => vec!["WS".to_owned()],
        "api_route" | "add_api_route" | "route" | "add_url_rule" => vec!["GET".to_owned()],
        last => vec![last.to_ascii_uppercase()],
    });
    let all = |place: Place| {
        let list = given.iter();
        list.map(|method| (method.clone(), place.clone())).collect()
    };
    let of_class = |name: &str| {
        let (to, class) = look.class(path, name)?;
        let own = own_methods(class);
        if own.is_empty() || call.of(&["methods"]).is_some() {
            return Some(all(Place::line(&to, class.line)));
        }
        let place = |line| Place::line(&to, line);
        Some(own.into_iter().map(|(m, line)| (m, place(line))).collect())
    };
    if let Some((name, line)) = &act.def {
        // A class below the decorator, as Flask-Smorest writes it.
        if let Some(found) = of_class(name) {
            return found;
        }
        return all(Place::line(path, *line));
    }
    let view = match kind {
        Kind::Flask | Kind::Blueprint => call.at(2, &["view_func"]),
        Kind::FastApi | Kind::Router => call.at(1, &["endpoint"]),
    };
    answer(look, path, view, call, &all, &of_class)
}

/// The code of a view that a call names.
fn answer(
    look: &Look<'_>,
    path: &str,
    view: Option<&Expr>,
    call: &Call,
    all: &dyn Fn(Place) -> Vec<Answer>,
    of_class: &dyn Fn(&str) -> Option<Vec<Answer>>,
) -> Vec<Answer> {
    match view {
        Some(Expr::Call(made)) if made.last() == "as_view" => {
            of_class(made.object()).unwrap_or_default()
        }
        // A view in a wrapper: `login_required(show)`.
        Some(Expr::Call(made)) => match made.args.first() {
            Some(inner) => answer(look, path, Some(inner), call, all, of_class),
            None => Vec::new(),
        },
        Some(Expr::Name(name)) => {
            let set = look.sets(path, name);
            if let Some((_, _, sets)) = &set
                && let Some(Expr::Call(made)) = sets.first().map(|set| &set.value)
                && made.last() == "as_view"
            {
                return of_class(made.object()).unwrap_or_default();
            }
            match look.code(path, name) {
                Some(place) => all(place),
                // A function inside the function that adds the route, or a
                // method of the same object.
                None if !name.contains('.') || name.starts_with("self.") => {
                    all(Place::line(path, call.line))
                }
                None => Vec::new(),
            }
        }
        _ => Vec::new(),
    }
}
