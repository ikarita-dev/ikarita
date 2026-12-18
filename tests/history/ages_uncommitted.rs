//! A description and the changes that are not committed (13b, "Changes
//! that are not committed"): a changed description, lines added above
//! it, lines removed inside it, a new file, and a rename.

use ikarita::history::AgeState;

use crate::history::ages::{age_of, ages};
use crate::history::support::Hist;

#[test]
fn a_changed_description_is_not_committed() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let lib = hist.repo.read("src/lib.rs");
    hist.repo
        .write("src/lib.rs", &lib.replace("The notes", "All notes"));
    let crate_age = age_of(&ages(&hist), "crate:shop-notes");
    assert_eq!(crate_age.state, AgeState::NotCommitted);
    assert_eq!(crate_age.words(), "Description changed, not committed.");
}

#[test]
fn lines_added_above_the_description_keep_its_age() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let added = hist.rev("HEAD");
    let lib = hist.repo.read("src/lib.rs");
    hist.repo
        .write("src/lib.rs", &format!("// A note.\n// Two.\n{lib}"));
    let manifest = hist.repo.read("Cargo.toml");
    hist.repo.write(
        "Cargo.toml",
        &manifest.replace(
            "version = \"0.1.0\"\n",
            "version = \"0.1.0\"\nauthors = []\n",
        ),
    );
    let all = ages(&hist);
    let crate_age = age_of(&all, "crate:shop-notes");
    assert_eq!(crate_age.state, AgeState::Committed, "{all:?}");
    assert_eq!(crate_age.commit.as_deref(), Some(added.as_str()));
}

#[test]
fn lines_removed_inside_the_description_are_a_change() {
    let hist = Hist::new();
    hist.repo
        .copy(&crate::harness::example("rust-one-crate").join("repo"));
    let lib = hist.repo.read("src/lib.rs");
    let three = lib.replace(
        "//! The notes of the shop staff, with their dates.\n",
        "//! The notes of the shop staff.\n//!\n//! With their dates.\n",
    );
    hist.repo.write("src/lib.rs", &three);
    hist.commit("2026-11-01T00:00:00Z");
    // The middle line goes: the range of now is lines 1 to 2.
    hist.repo
        .write("src/lib.rs", &three.replacen("//!\n", "", 1));
    let all = ages(&hist);
    assert_eq!(
        age_of(&all, "crate:shop-notes").state,
        AgeState::NotCommitted,
        "{all:?}"
    );
}

#[test]
fn a_new_file_is_not_committed_and_the_others_keep_their_age() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    let lib = hist.repo.read("src/lib.rs");
    hist.repo.write("src/lib.rs", &format!("{lib}mod fresh;\n"));
    hist.repo.write("src/fresh.rs", "//! A new module.\n");
    let all = ages(&hist);
    assert_eq!(
        age_of(&all, "module:shop-files::fresh").state,
        AgeState::NotCommitted
    );
    assert_eq!(age_of(&all, "crate:shop-files").state, AgeState::Committed);
    // Staged, the new file is `A` in the index: still not committed.
    hist.repo.git(&["add", "src/fresh.rs"]);
    let all = ages(&hist);
    assert_eq!(
        age_of(&all, "module:shop-files::fresh").state,
        AgeState::NotCommitted
    );
}

#[test]
fn a_rename_keeps_the_age_of_the_old_path() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    let added = hist.rev("HEAD");
    hist.repo
        .write("src/orders/leftover.rs", "// Changed.\npub fn old() {}\n");
    hist.commit("2026-11-02T00:00:00Z");
    hist.repo.git(&["mv", "src/orders.rs", "src/orders/mod.rs"]);
    let all = ages(&hist);
    let orders = age_of(&all, "module:shop-files::orders");
    assert_eq!(orders.state, AgeState::Committed, "{all:?}");
    assert_eq!(orders.commit.as_deref(), Some(added.as_str()));
    // The count reads the old path at HEAD, and the other file.
    assert_eq!(orders.after, Some(1));
    // A rename whose text changed so much that git sees a new file.
    hist.repo.write(
        "src/orders/mod.rs",
        "//! The orders, now in a folder, with a longer text that git does not match.\n",
    );
    let all = ages(&hist);
    assert_eq!(
        age_of(&all, "module:shop-files::orders").state,
        AgeState::NotCommitted
    );
}
