//! The match of a path with a route (22c, "The match of a path"): segment
//! by segment, with the dynamic and the catch-all segments of the
//! frameworks, and an open path whose end is not known.

/// How a route matches a path: `Some(true)` when each segment is equal,
/// `Some(false)` when a dynamic or a catch-all segment matched or the
/// path is open, `None` when it does not match.
///
/// `route` and `path` are route paths (`/api/items/[id]`); an open path
/// (`/api/v1/items/` of `` `/api/v1/items/${id}` ``) can have fewer
/// segments, and its last segment only has to be the start of the segment
/// of the route.
#[must_use]
pub fn route_match(route: &str, path: &str, open: bool) -> Option<bool> {
    let route: Vec<&str> = route.split('/').filter(|s| !s.is_empty()).collect();
    let mut segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    // The last segment of an open path that does not end with `/` is only
    // the start of a segment.
    let partial = open && !path.ends_with('/') && !segments.is_empty();
    let last = if partial { segments.pop() } else { None };
    walk(&route, &segments, last, open).map(|exact| exact && !open)
}

/// The match of the rest of the route with the rest of the path.
fn walk(route: &[&str], path: &[&str], last: Option<&str>, open: bool) -> Option<bool> {
    let Some((first, rest)) = route.split_first() else {
        return (path.is_empty() && last.is_none()).then_some(true);
    };
    if let Some(optional) = catch_all(first) {
        // The rest of the path, one segment or more; `[[...x]]` also none.
        let some = !path.is_empty() || last.is_some();
        return (some || optional || (open && path.is_empty())).then_some(false);
    }
    let Some((segment, after)) = path.split_first() else {
        return match last {
            Some(start) => (dynamic(first) || first.starts_with(start)).then_some(false),
            // An open path with fewer segments, or the optional rest.
            None if open => Some(false),
            None => rest_optional(route).then_some(false),
        };
    };
    if dynamic(first) {
        walk(rest, after, last, open).map(|_| false)
    } else if first == segment {
        walk(rest, after, last, open)
    } else {
        None
    }
}

/// `Some(optional)` for a catch-all segment: `[...x]`, `{*x}`, `*x`, and
/// `[[...x]]`, which also matches no segment.
fn catch_all(segment: &str) -> Option<bool> {
    if is_python_rest(segment) {
        return Some(false);
    }
    if segment.starts_with("[[...") && segment.ends_with("]]") {
        Some(true)
    } else if (segment.starts_with("[...") && segment.ends_with(']'))
        || (segment.starts_with("{*") && segment.ends_with('}'))
        || (segment.starts_with('*') && segment.len() > 1)
    {
        Some(false)
    } else {
        None
    }
}

/// The rest of a path in the frameworks of Python (32g): `<path:x>` of Django
/// and Flask, `{x:path}` of FastAPI.
fn is_python_rest(segment: &str) -> bool {
    (segment.starts_with("<path:") && segment.ends_with('>'))
        || (segment.starts_with('{') && segment.ends_with(":path}"))
}

/// A dynamic segment: `[x]`, `[x=m]`, `[[x]]`, `{x}`, `<x>`, `<int:x>`, `:x`, `$x`.
fn dynamic(segment: &str) -> bool {
    (segment.starts_with('[') && segment.ends_with(']'))
        || (segment.starts_with('{') && segment.ends_with('}'))
        || (segment.starts_with('<') && segment.ends_with('>'))
        || (segment.len() > 1 && (segment.starts_with(':') || segment.starts_with('$')))
}

/// True when the rest of the route is one optional catch-all.
fn rest_optional(route: &[&str]) -> bool {
    matches!(route, [only] if catch_all(only) == Some(true))
}

#[cfg(test)]
mod tests {
    use super::route_match;

    #[test]
    fn each_kind_of_segment() {
        assert_eq!(route_match("/api/orders", "/api/orders", false), Some(true));
        assert_eq!(route_match("/api/orders", "/api/order", false), None);
        assert_eq!(
            route_match("/api/orders/[id]", "/api/orders/7", false),
            Some(false)
        );
        assert_eq!(
            route_match("/items/[id=int]", "/items/7", false),
            Some(false)
        );
        assert_eq!(route_match("/items/[[id]]", "/items/7", false), Some(false));
        assert_eq!(
            route_match("/api/orders/{id}", "/api/orders/7", false),
            Some(false)
        );
        assert_eq!(
            route_match("/api/orders/:id", "/api/orders/7", false),
            Some(false)
        );
        assert_eq!(
            route_match("/api/orders/$id", "/api/orders/7", false),
            Some(false)
        );
        assert_eq!(
            route_match("/api/auth/[...all]", "/api/auth/a/b", false),
            Some(false)
        );
        assert_eq!(route_match("/api/auth/[...all]", "/api/auth", false), None);
        assert_eq!(
            route_match("/docs/[[...path]]", "/docs", false),
            Some(false)
        );
        assert_eq!(
            route_match("/files/{*rest}", "/files/a/b", false),
            Some(false)
        );
        assert_eq!(route_match("/files/*rest", "/files/a", false), Some(false));
        assert_eq!(route_match("/", "/", false), Some(true));
        assert_eq!(route_match("/api", "/api/x", false), None);
    }

    #[test]
    fn the_segments_of_the_python_frameworks() {
        for (route, path, found) in [
            ("/orders/<int:id>/", "/orders/7", Some(false)),
            ("/orders/<id>/close/", "/orders/7/close/", Some(false)),
            ("/orders/<int:id>/", "/orders", None),
            ("/files/<path:rest>", "/files/a/b", Some(false)),
            ("/files/{rest:path}", "/files/a/b", Some(false)),
            ("/files/{rest:path}", "/files", None),
            ("/items/{id:int}", "/items/7/x", None),
        ] {
            assert_eq!(route_match(route, path, false), found, "{route} {path}");
        }
    }

    #[test]
    fn open_and_closed() {
        assert_eq!(
            route_match("/api/v1/items/{id}", "/api/v1/items/", true),
            Some(false)
        );
        assert_eq!(
            route_match("/api/v1/items/{id}", "/api/v1/items/", false),
            None
        );
        assert_eq!(
            route_match("/api/forecast", "/api/forecast", true),
            Some(false)
        );
        assert_eq!(
            route_match("/api/forecasts", "/api/forecast", true),
            Some(false)
        );
        assert_eq!(route_match("/api/places", "/api/forecast", true), None);
        assert_eq!(
            route_match("/api/orders/[id]", "/api/orders/", true),
            Some(false)
        );
    }
}
