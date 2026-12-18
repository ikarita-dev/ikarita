//! The source folder of a Nuxt app (25b, "The source folder"; D384).
//! Nuxt 2 and 3 keep `pages/`, `components/` and `layouts/` in the App
//! folder; Nuxt 4 keeps them in `app/`. The reader does not read `srcDir`
//! of `nuxt.config.*`: it is code.

use crate::paths::in_folder;
use crate::scan::Repo;

/// True when the folder has `pages/`, `components/`, `layouts/` or
/// `app.vue`.
fn has_sources(repo: &Repo<'_>, folder: &str) -> bool {
    ["pages", "components", "layouts"]
        .iter()
        .any(|name| repo.has_folder(&in_folder(folder, name)))
        || repo.has(&in_folder(folder, "app.vue"))
}

/// The source folder of the Nuxt app in `folder`: the App folder, except
/// when it has none of the sources and `app/` (else `src/`) has one.
pub(crate) fn source_folder(repo: &Repo<'_>, folder: &str) -> String {
    if has_sources(repo, folder) {
        return folder.to_owned();
    }
    ["app", "src"]
        .iter()
        .map(|name| in_folder(folder, name))
        .find(|base| has_sources(repo, base))
        .unwrap_or_else(|| folder.to_owned())
}

#[cfg(test)]
mod tests {
    use super::source_folder;
    use crate::support::repo;

    #[test]
    fn the_source_folder_of_nuxt_2_3_and_4() {
        let two = repo(&[("package.json", "{}"), ("pages/index.vue", "")]);
        assert_eq!(source_folder(&two, "."), ".");
        let three = repo(&[("web/app.vue", ""), ("web/src/pages/a.vue", "")]);
        assert_eq!(source_folder(&three, "web"), "web");
        let four = repo(&[("app/app.vue", ""), ("app/pages/index.vue", "")]);
        assert_eq!(source_folder(&four, "."), "app");
        let src = repo(&[("src/components/A.vue", "")]);
        assert_eq!(source_folder(&src, "."), "src");
        let none = repo(&[("server/api/a.ts", "")]);
        assert_eq!(source_folder(&none, "."), ".");
    }
}
