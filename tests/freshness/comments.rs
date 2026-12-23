//! The hash of the code leaves out comments (29a, D595): after `describe --import`, a team can delete its old comments and no text says that the code changed. Each language that the tool reads.

use super::describe::{BY, FILE, with_alpha};
use super::support::Fresh;
use crate::harness::TestRepo;

const NONE: &str = "ikarita: no code changed after its description.\n";

fn stale(repo: &TestRepo) -> String {
    let ran = repo.run(&["describe", "--stale"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.stdout
}

#[test]
fn the_comments_of_an_import_can_go() {
    let fresh = Fresh::new();
    let manifest = fresh.repo.read("Cargo.toml");
    assert_eq!(fresh.tool(&["describe", "--import"]).code, Some(0));
    fresh.commit("import");
    for path in ["src/lib.rs", "src/main.rs"] {
        let text = fresh.repo.read(path);
        let lines = text
            .lines()
            .skip_while(|line| line.starts_with("//!") || line.is_empty());
        let bare: String = lines.map(|line| format!("{line}\n")).collect();
        assert_ne!(bare, text, "{path} has a comment");
        fresh.repo.write(path, &bare);
    }
    fresh
        .repo
        .write("Cargo.toml", &format!("# A note.\n\n{manifest}"));
    assert_eq!(stale(&fresh.repo), NONE);
    fresh.commit("no comments");
    let words = "The code changed after this text";
    let pages = fresh.git_ran(&["grep", "-l", words, "--", "docs"]);
    assert_eq!(pages.stdout, "");
}

/// For each language: a file, a comment for its first line, and a change
/// of its code. A comment changes nothing; the code does.
#[test]
fn each_language_leaves_out_its_comments() {
    for (example, path, comment, code) in [
        (
            "rust-one-crate",
            "src/lib.rs",
            "// a\n/* b */\n",
            "\nfn new_one() {}\n",
        ),
        (
            "go-root-module",
            "inventory.go",
            "// a\n\n",
            "\nfunc newOne() {}\n",
        ),
        (
            "js-one-package",
            "src/main.tsx",
            "/** a */\n\n",
            "\nnewOne();\n",
        ),
        (
            "js-vue-vite",
            "src/components/TopBar.vue",
            "<!-- a -->\n\n",
            "\n<style></style>\n",
        ),
        (
            "ruby-rails-routes",
            "app/models/note.rb",
            "# a\n",
            "\nNEW = 1\n",
        ),
    ] {
        let repo = TestRepo::with_example(example);
        let old = repo.read(path);
        let ran = repo.run(&["describe", path, "What it does.", BY]);
        assert_eq!(ran.code, Some(0), "{example}: {ran:?}");
        repo.write(path, &format!("{comment}{old}"));
        assert_eq!(stale(&repo), NONE, "{example}: a comment");
        // With CR LF line ends too.
        repo.write(path, &format!("{comment}{old}").replace('\n', "\r\n"));
        assert_eq!(stale(&repo), NONE, "{example}: CR LF");
        repo.write(path, &format!("{old}{code}"));
        assert_ne!(stale(&repo), NONE, "{example}: the code");
    }
}

/// PHP (31b, D598): the open tag comes before a comment, an attribute and
/// an annotation are code, and a Blade file has the hash of its bytes.
#[test]
fn a_php_file_leaves_out_its_comments() {
    let repo = TestRepo::with_example("php-laravel-shop");
    let path = "app/Models/Order.php";
    let old = repo.read(path);
    let ran = repo.run(&["describe", path, "What it does.", BY]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let start = "/**\n * One purchase";
    for text in [
        old.replace(start, "// a\n# b\n/**\n * Another purchase"),
        old.replace("final class", "/* c */\nfinal class"),
        old.replace('\n', "\r\n"),
    ] {
        assert_ne!(text, old);
        repo.write(path, &text);
        assert_eq!(stale(&repo), NONE, "{text}");
    }
    for text in [
        old.replace("#[ObservedBy", "#[Observed"),
        old.replace(start, "/**\n * @ORM\\Entity\n * One purchase"),
        old.replace("<?php\n", "<?php\ndeclare(strict_types=1);\n"),
        format!("<!-- a -->\n{old}"),
    ] {
        assert_ne!(text, old);
        repo.write(path, &text);
        assert_ne!(stale(&repo), NONE, "{text}");
    }
}

/// A comment that the language reads is code, and a file that does not
/// parse has the hash of its bytes.
#[test]
fn a_directive_and_a_broken_file() {
    let repo = TestRepo::with_example("go-root-module");
    let path = "inventory.go";
    let old = repo.read(path);
    repo.write(path, &format!("//go:generate one\n\n{old}"));
    assert_eq!(repo.run(&["describe", path, "A.", BY]).code, Some(0));
    repo.write(path, &format!("//go:generate two\n\n{old}"));
    assert_ne!(stale(&repo), NONE);
    let fresh = with_alpha();
    fresh.repo.write("src/alpha.rs", "// a\nfn {\n");
    assert_eq!(
        fresh.tool(&["describe", "src/alpha.rs", "A.", BY]).code,
        Some(0)
    );
    assert_eq!(stale(&fresh.repo), NONE);
    fresh.repo.write("src/alpha.rs", "// b\nfn {\n");
    assert_ne!(stale(&fresh.repo), NONE);
    assert!(fresh.repo.read(FILE).contains("code = \"sha256:"));
}
