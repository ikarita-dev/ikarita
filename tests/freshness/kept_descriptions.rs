//! The descriptions while ikarita cannot read a file (29a, "A file that ikarita cannot read"; D985): for each reader, a commit with a broken file and a commit with its repair give the first map again, with `map` and with the hook.

use std::collections::BTreeMap;
use std::fs;

use super::describe::describe;
use super::support::{Fresh, line_with};

/// One app of the tests: its files, the file that breaks, and the parts with
/// a text.
struct Case {
    files: &'static [(&'static str, &'static str)],
    manifest: &'static str,
    parts: &'static [&'static str],
}

const JS: Case = Case {
    files: &[
        (
            "web/package.json",
            "{\"name\":\"web\",\"dependencies\":{\"express\":\"4\"}}\n",
        ),
        (
            "web/src/index.js",
            "const app = require(\"express\")();\napp.listen(3000);\n",
        ),
    ],
    manifest: "web/package.json",
    parts: &["web/package.json", "web/src/index.js"],
};

const VERCEL: Case = Case {
    files: &[
        (
            "web/package.json",
            "{\"name\":\"web\",\"dependencies\":{\"express\":\"4\"}}\n",
        ),
        (
            "web/src/index.js",
            "const app = require(\"express\")();\napp.listen(3000);\n",
        ),
        (
            "web/vercel.json",
            "{\"crons\":[{\"path\":\"/api/clean\",\"schedule\":\"0 5 * * *\"}]}\n",
        ),
    ],
    manifest: "web/vercel.json",
    parts: &["vercel-cron:/api/clean", "web/src/index.js"],
};

const PHP: Case = Case {
    files: &[
        (
            "shop/composer.json",
            "{\"name\":\"tests/shop\",\"autoload\":{\"psr-4\":{\"Shop\\\\\":\"src/\"}}}\n",
        ),
        (
            "shop/src/Order.php",
            "<?php\nnamespace Shop;\nclass Order {}\n",
        ),
    ],
    manifest: "shop/composer.json",
    parts: &["shop/composer.json", "shop/src/Order.php"],
};

const PYTHON: Case = Case {
    files: &[
        (
            "api/pyproject.toml",
            "[project]\nname = \"api\"\nversion = \"1\"\n",
        ),
        ("api/api/__init__.py", ""),
        ("api/api/orders.py", "def orders():\n    return []\n"),
    ],
    manifest: "api/pyproject.toml",
    parts: &["api/pyproject.toml", "api/api/orders.py"],
};

const RUBY: Case = Case {
    files: &[
        (
            "pay/pay.gemspec",
            "Gem::Specification.new do |s|\n  s.name = \"pay\"\n  s.files = [\"lib/pay.rb\"]\nend\n",
        ),
        ("pay/lib/pay.rb", "module Pay\n  def self.pay\n  end\nend\n"),
    ],
    manifest: "pay/pay.gemspec",
    parts: &["pay/pay.gemspec", "pay/lib/pay.rb"],
};

const RUST: Case = Case {
    files: &[
        ("src/lib.rs", "pub mod orders;\npub fn start() {}\n"),
        ("src/orders.rs", "pub fn orders() {}\n"),
    ],
    manifest: "src/lib.rs",
    parts: &["src/orders.rs"],
};

/// The case with its texts and its map, committed.
fn described(case: &Case) -> Fresh {
    let fresh = Fresh::new();
    for (path, text) in case.files {
        fresh.repo.write(path, text);
    }
    fresh.commit("app");
    for part in case.parts {
        describe(&fresh, part, "Does the work of the shop.");
    }
    fresh.commit("texts");
    fresh
}

fn map_of(fresh: &Fresh) -> BTreeMap<String, Vec<u8>> {
    crate::harness::files(&fresh.root().join("docs"))
}

/// The ways to break a file: a conflict of git, a half of an edit, and a
/// file with nothing (for a code file, that is a removal).
fn broken(path: &str, text: &str) -> Vec<String> {
    let mut all = vec![
        format!("<<<<<<< HEAD\n{text}=======\n{text}>>>>>>> other\n"),
        format!("{text}\nxx ( {{ [ \"\n"),
    ];
    if !path.ends_with(".rs") {
        all.push(String::new());
    }
    all
}

fn each_way_gives_the_first_map_again(case: &Case) {
    let fresh = described(case);
    let first = map_of(&fresh);
    let good = fresh.repo.read(case.manifest);
    for text in broken(case.manifest, &good) {
        for map in [true, false] {
            fresh.repo.write(case.manifest, &text);
            if map {
                let ran = fresh.tool(&["map"]);
                assert_eq!(ran.code, Some(0), "{text}\n{ran:?}");
                assert!(!ran.stderr.contains("removed the desc"), "{ran:?}");
            }
            fresh.commit("broken");
            // A second commit in the broken state changes nothing.
            fresh.repo.write("notes.txt", &format!("{map} {text}"));
            fresh.commit("notes");
            assert_eq!(fresh.tool(&["check"]).code, Some(0), "{text}");
            fresh.repo.write(case.manifest, &good);
            if map {
                assert_eq!(fresh.tool(&["map"]).code, Some(0));
            }
            fresh.commit("repaired");
            assert!(first == map_of(&fresh), "{} with {text}", case.manifest);
        }
    }
}

#[test]
fn a_broken_package_json_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&JS);
}

#[test]
fn a_broken_vercel_json_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&VERCEL);
}

#[test]
fn a_broken_composer_json_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&PHP);
}

#[test]
fn a_broken_pyproject_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&PYTHON);
}

#[test]
fn a_broken_gemspec_keeps_the_descriptions() {
    each_way_gives_the_first_map_again(&RUBY);
}

#[test]
fn a_broken_rust_file_keeps_the_descriptions_of_its_modules() {
    each_way_gives_the_first_map_again(&RUST);
}

#[test]
fn the_terminal_names_the_file_and_prune_removes_nothing() {
    let fresh = described(&JS);
    let good = fresh.repo.read(JS.manifest);
    fresh.repo.write(JS.manifest, "<<<<<<< HEAD\n");
    let line = "ikarita: cannot read web/package.json, so ikarita keeps 2 descriptions. Their parts are not on the map now. Repair the file, and the text shows again.";
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "broken"]);
    assert_eq!(line_with(&commit.stderr, "cannot read"), line);
    for command in ["map", "check"] {
        let ran = fresh.tool(&[command]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(line_with(&ran.stderr, "cannot read"), line);
        assert!(!ran.stderr.contains("--prune"), "{ran:?}");
    }
    let before = map_of(&fresh);
    let prune = fresh.tool(&["describe", "--prune"]);
    assert_eq!(prune.code, Some(2), "{prune:?}");
    assert_eq!(
        prune.stderr,
        "ikarita: removed nothing: ikarita cannot read web/package.json, so these parts can come back. Repair the file first. To remove one text now, run \"ikarita describe <name> --remove\" with its name:\n  js-app:web\n  js-file:web/src/index.js\n"
    );
    assert!(before == map_of(&fresh));
    // One text goes on purpose, by its name.
    let one = fresh.tool(&["describe", "js-file:web/src/index.js", "--remove"]);
    assert_eq!(one.code, Some(0), "{one:?}");
    let line = line_with(
        &fresh.tool(&["check"]).stderr.clone(),
        "keeps 1 description. Its part is",
    )
    .to_owned();
    assert!(line.starts_with("ikarita: cannot read web/package.json"));
    // A repaired file: a part that is really gone has the usual warning.
    fresh.repo.write(JS.manifest, &good);
    fs::remove_file(fresh.root().join("web/src/index.js")).expect("removed");
    fresh.commit("repaired");
    assert_eq!(fresh.tool(&["describe", "--prune"]).code, Some(0));
}

#[test]
fn a_repository_with_a_broken_file_and_no_text_at_risk_has_no_line() {
    let fresh = Fresh::new();
    fresh
        .repo
        .write("tools/template/package.json", "{{name}}\n");
    fresh.commit("template");
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0));
    assert!(!ran.stderr.contains("cannot read"), "{ran:?}");
}

#[test]
fn a_deleted_manifest_removes_the_descriptions_as_before() {
    let fresh = described(&JS);
    fs::remove_file(fresh.root().join(JS.manifest)).expect("removed");
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "gone"]);
    assert!(
        commit
            .stderr
            .contains("removed the description of js-app:web: the part is gone."),
        "{commit:?}"
    );
}

#[test]
fn a_conflict_that_the_parser_accepts_keeps_the_descriptions() {
    let fresh = Fresh::of("ruby-rails-shop");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("map");
    describe(&fresh, "template-folder:app/views", "Holds the pages.");
    fresh.commit("text");
    let first = map_of(&fresh);
    let path = "config/application.rb";
    let good = fresh.repo.read(path);
    fresh.repo.write(path, &broken(path, &good)[0]);
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "broken"]);
    let line = "ikarita: cannot read all of config/application.rb, so ikarita keeps 1 description. Its part is not on the map now. Repair the file, and the text shows again. If a part is really gone, run: ikarita describe --prune";
    assert_eq!(line_with(&commit.stderr, "cannot read"), line);
    assert_eq!(
        line_with(&fresh.tool(&["check"]).stderr, "cannot read"),
        line
    );
    fresh.repo.write(path, &good);
    fresh.commit("repaired");
    assert!(first == map_of(&fresh));
}

#[test]
fn a_manifest_that_stops_the_map_changes_no_description() {
    let fresh = described(&RUST);
    let first = map_of(&fresh);
    let good = fresh.repo.read("Cargo.toml");
    for text in broken("Cargo.toml", &good) {
        fresh.repo.write("Cargo.toml", &text);
        assert_eq!(fresh.tool(&["map"]).code, Some(2), "{text}");
        fresh.commit("broken");
        assert!(first == map_of(&fresh), "{text}");
        fresh.repo.write("Cargo.toml", &good);
        fresh.commit("repaired");
        assert!(first == map_of(&fresh), "{text}");
    }
}
