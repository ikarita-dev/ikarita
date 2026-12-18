//! The rule of the descriptions for each kind of part (D342): when a
//! change touches a crate, a JavaScript App and its files, a Go module and
//! a Go package.

use super::descriptions::check;
use super::support::Fresh;
use crate::harness::TestRepo;

#[test]
fn a_crate_counts_when_its_manifest_or_its_root_file_changes() {
    let fresh = Fresh::with_template();
    let lib = fresh.repo.read("src/lib.rs");
    fresh.repo.write(
        "src/lib.rs",
        lib.trim_start_matches(|c| c != '\n').trim_start(),
    );
    let manifest = fresh.repo.read("Cargo.toml");
    let manifest = manifest.replace("description = \"Keeps the notes of the shop staff.\"\n", "");
    fresh.repo.write("Cargo.toml", &manifest);
    fresh.commit("no description");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert!(
        ran.stdout.contains(
            "error: no description: src/lib.rs. Write a //! comment at the top of the file, or a description in its Cargo.toml."
        ),
        "{}",
        ran.stdout
    );
    let manifest = fresh.repo.read("Cargo.toml");
    fresh.repo.write("Cargo.toml", &format!("{manifest}\n"));
    fresh.commit("manifest");
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(1));
    // The root file of the binary is the place of the binary part (D366),
    // not of the crate.
    fresh
        .repo
        .write("src/main.rs", "//! Prints nothing.\n\nfn main() {}\n");
    fresh.commit("main");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(
        ran.code,
        Some(0),
        "a binary root file is not the main root: {}",
        ran.stdout
    );
}

/// The example with the template `doc`, committed with its map.
fn mapped(example: &str) -> TestRepo {
    let repo = TestRepo::with_example(example);
    repo.write("ikarita.toml", "[descriptions]\ntemplate = \"doc\"\n");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.commit_all();
    repo
}

/// Commits each change with the map.
fn commit_mapped(repo: &TestRepo) {
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.commit_all();
}

#[test]
fn the_parts_of_a_javascript_app() {
    let repo = mapped("js-one-package");
    // An old file with no description (main.tsx) does not count while it
    // does not change; a described file and a folder never count.
    let cart = repo.read("src/Cart.tsx");
    repo.write("src/Cart.tsx", &format!("{cart}\n"));
    commit_mapped(&repo);
    assert_eq!(check(&repo, "HEAD~1", &[]).code, Some(0));
    let main = repo.read("src/main.tsx");
    repo.write("src/main.tsx", &format!("{main}\n"));
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stdout.contains(
            "error: no description: src/main.tsx. Write it at the top of the file, as ikarita.toml says."
        ),
        "{}",
        ran.stdout
    );
    assert!(!ran.stdout.contains("folder"), "{}", ran.stdout);
    // The App counts when its package.json changes.
    repo.write("package.json", "{ \"name\": \"shop-web\", \"dependencies\": { \"react\": \"^19.0.0\" }, \"devDependencies\": { \"vite\": \"^7.0.0\" } }\n");
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert!(
        ran.stdout.contains(
            "error: no description: package.json. Write a \"description\" in the package.json, or write it at the top of its entry file, as ikarita.toml says."
        ),
        "{}",
        ran.stdout
    );
}

#[test]
fn the_parts_of_a_go_module() {
    let repo = mapped("go-root-module");
    repo.write(
        "store/shelf.go",
        "package store\n\nfunc Size() int { return 1 }\n",
    );
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.stdout.contains("error: no description: store/shelf.go. Write a comment that starts with \"// Package <name>\""),
        "{}",
        ran.stdout
    );
    // The module counts when its go.mod changes; its description is the
    // comment of the package in its folder.
    let package = repo.read("inventory.go");
    repo.write(
        "inventory.go",
        package.trim_start_matches(|c| c != '\n').trim_start(),
    );
    let module = repo.read("go.mod");
    repo.write("go.mod", &format!("{module}\n"));
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert!(
        ran.stdout
            .contains("error: no description: go.mod. Write the package comment"),
        "{}",
        ran.stdout
    );
    assert!(
        ran.stdout
            .contains("error: no description: inventory.go. Write a comment"),
        "{}",
        ran.stdout
    );
}

#[test]
fn a_component_file_names_its_script_block_or_an_html_comment() {
    let repo = mapped("js-vue-vite");
    for path in [
        "src/views/Home.vue",
        "src/components/TopBar.vue",
        "src/components/Legacy.vue",
    ] {
        let text = repo.read(path);
        repo.write(path, &format!("{text}\n"));
    }
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1));
    for line in [
        "error: no description: src/views/Home.vue. Write it at the top of its first <script> block, as ikarita.toml says.",
        "error: no description: src/components/TopBar.vue. Write it in an HTML comment on the first line of the file.",
        "error: no description: src/components/Legacy.vue. Write it in an HTML comment on the first line of the file.",
    ] {
        assert!(ran.stdout.contains(line), "{line}\n{}", ran.stdout);
    }
    let astro = mapped("js-component-files");
    let text = astro.read("src/pages/index.astro");
    astro.write("src/pages/index.astro", &format!("{text}\n"));
    commit_mapped(&astro);
    let ran = check(&astro, "HEAD~1", &[]);
    assert!(
        ran.stdout.contains(
            "error: no description: src/pages/index.astro. Write it at the top of its --- block, as ikarita.toml says."
        ),
        "{}",
        ran.stdout
    );
}
