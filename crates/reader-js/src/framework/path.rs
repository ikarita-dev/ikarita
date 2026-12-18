//! The route path of a file of a framework (22c, "The route path").

/// The router of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Router {
    NextApp,
    NextPages,
    Astro,
    SvelteKit,
}

/// The route path of `path` under the routes folder `root`, or `None` when
/// the file gives no item. With `by_folder`, the folders give the path and
/// the file name is fixed; else the file path without its last extension
/// gives it, with a last segment `index` left out.
pub(crate) fn route_path(
    router: Router,
    root: &str,
    path: &str,
    by_folder: bool,
) -> Option<String> {
    let below = path.strip_prefix(root)?.strip_prefix('/')?;
    let mut names: Vec<&str> = below.split('/').collect();
    let file = names.pop()?;
    if !by_folder {
        let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
        if stem.starts_with('_') {
            return None;
        }
        names.push(stem);
        if names.last() == Some(&"index") {
            names.pop();
        }
    }
    let mut segments = Vec::with_capacity(names.len());
    for name in names {
        match segment(router, name) {
            Segment::Keep => segments.push(name),
            Segment::Omit => {}
            Segment::NoItem => return None,
        }
    }
    Some(format!("/{}", segments.join("/")))
}

enum Segment {
    Keep,
    Omit,
    NoItem,
}

/// What a folder name does in the path of its router.
fn segment(router: Router, name: &str) -> Segment {
    let intercept = ["(.)", "(..)", "(...)"]
        .iter()
        .any(|start| name.starts_with(start));
    let group = name.starts_with('(') && name.ends_with(')');
    match router {
        Router::NextApp if intercept || name.starts_with('_') => Segment::NoItem,
        Router::NextApp if group || name.starts_with('@') => Segment::Omit,
        Router::SvelteKit if group => Segment::Omit,
        Router::NextPages | Router::Astro if name.starts_with('_') => Segment::NoItem,
        _ => Segment::Keep,
    }
}

#[cfg(test)]
mod tests {
    use super::{Router, route_path};

    fn next(path: &str) -> Option<String> {
        route_path(Router::NextApp, "app", path, true)
    }

    #[test]
    fn the_rows_of_the_table() {
        assert_eq!(next("app/page.tsx").as_deref(), Some("/"));
        assert_eq!(next("app/(shop)/cart/page.tsx").as_deref(), Some("/cart"));
        assert_eq!(next("app/@modal/login/page.tsx").as_deref(), Some("/login"));
        assert_eq!(next("app/_lib/page.tsx"), None);
        assert_eq!(next("app/@modal/(.)photo/[id]/page.tsx"), None);
        assert_eq!(next("app/(..)photo/page.tsx"), None);
        assert_eq!(
            next("app/docs/[[...path]]/page.mdx").as_deref(),
            Some("/docs/[[...path]]")
        );
        let pages = |p| route_path(Router::NextPages, "pages", p, false);
        assert_eq!(pages("pages/index.tsx").as_deref(), Some("/"));
        assert_eq!(pages("pages/blog/index.tsx").as_deref(), Some("/blog"));
        assert_eq!(pages("pages/blog/[id].tsx").as_deref(), Some("/blog/[id]"));
        assert_eq!(pages("pages/_app.tsx"), None);
        assert_eq!(pages("pages/(shop)/a.tsx").as_deref(), Some("/(shop)/a"));
        assert_eq!(pages("pages/_lib/a.tsx"), None);
        let astro = |p| route_path(Router::Astro, "src/pages", p, false);
        assert_eq!(astro("src/pages/feed.xml.ts").as_deref(), Some("/feed.xml"));
        assert_eq!(astro("src/pages/_draft.astro"), None);
        let kit = |p| route_path(Router::SvelteKit, "src/routes", p, true);
        assert_eq!(kit("src/routes/+page.svelte").as_deref(), Some("/"));
        assert_eq!(
            kit("src/routes/(app)/settings/+page.svelte").as_deref(),
            Some("/settings")
        );
        assert_eq!(kit("src/routes/_x/+page.svelte").as_deref(), Some("/_x"));
        assert_eq!(
            kit("src/routes/items/[id=int]/+page.svelte").as_deref(),
            Some("/items/[id=int]")
        );
    }
}
