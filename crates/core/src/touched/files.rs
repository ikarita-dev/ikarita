//! Which changed files count for the reader of a pull request (D1043): not a test, not a document and not a manifest.

/// The files that name an App and its packages. A new version of a package
/// changes no code of the repository.
const MANIFESTS: [&str; 10] = [
    "Cargo.toml",
    "Gemfile",
    "Pipfile",
    "composer.json",
    "go.mod",
    "package.json",
    "pyproject.toml",
    "requirements.txt",
    "setup.cfg",
    "setup.py",
];

const DOCUMENTS: [&str; 5] = [".md", ".mdx", ".rst", ".adoc", ".txt"];

const TEST_FOLDERS: [&str; 3] = ["test", "tests", "__tests__"];

const TEST_ENDINGS: [&str; 6] = [
    "_test.go",
    "_test.py",
    "_test.rb",
    "_spec.rb",
    "Test.php",
    "/tests.rs",
];

/// True for a file with tests, by its path.
pub(super) fn is_test(path: &str) -> bool {
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
    // `cart.test.ts`, `cart.spec.js`.
    let mut steps = name.rsplit('.').skip(1);
    let is_named = steps
        .next()
        .is_some_and(|step| matches!(step, "test" | "spec") && steps.next().is_some());
    is_named
        || folders.split('/').any(|step| TEST_FOLDERS.contains(&step))
        || TEST_ENDINGS.iter().any(|end| path.ends_with(end))
        || (name.starts_with("test_") && name.ends_with(".py"))
}

pub(super) fn is_document(path: &str) -> bool {
    DOCUMENTS.iter().any(|end| path.ends_with(end))
}

pub(super) fn is_manifest(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    MANIFESTS.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::{is_document, is_manifest, is_test};

    #[test]
    fn a_test_is_known_by_its_path() {
        for path in [
            "tests/a.rs",
            "app/__tests__/a.js",
            "src/a/tests.rs",
            "a/cart.test.ts",
            "cart.spec.js",
            "a_test.go",
            "spec/models/user_spec.rb",
            "app/test_cart.py",
            "src/CartTest.php",
        ] {
            assert!(is_test(path), "{path}");
        }
        for path in [
            "src/test.rs",
            "src/contests.rs",
            "app/latest/a.js",
            "internal/spec/a.go",
            "spec.js",
        ] {
            assert!(!is_test(path), "{path}");
        }
        assert!(is_document("docs/a.md") && !is_document("a.rs"));
        assert!(is_manifest("a/Cargo.toml") && !is_manifest("a/cargo.rs"));
    }
}
