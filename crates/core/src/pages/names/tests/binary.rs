//! The page of a binary part of a crate with a library (09a, D366).

use ikarita_model::{PartKind, Role};

use super::{part, paths};

/// A part whose key is a path below a part whose key is not (the binary
/// of a crate) sits in the folder of the page of its parent, as kind `-`
/// E(label): a module name has no `-`, so `binary-plan.md` never meets
/// the page `plan.md` of a module `plan` (D366, D369). The core takes the
/// kind from the data; it names no kind.
#[test]
fn the_page_of_a_binary_is_bin_and_the_target_name_next_to_the_modules() {
    const CRATE: PartKind = PartKind::new("crate", Role::App, "crate");
    const MODULE: PartKind = PartKind::new("module", Role::Inside, "module");
    const BINARY: PartKind = PartKind::new("binary", Role::Inside, "binary");
    let shop = Some("crate:shop-cli");
    let parts = [
        part("crate:shop-cli", &CRATE, "shop-cli", None),
        part("binary:src/main.rs", &BINARY, "shop-cli", shop),
        part("binary:src/bin/plan.rs", &BINARY, "plan", shop),
        part("binary:src/bin/Index.rs", &BINARY, "Index", shop),
        part("module:shop-cli::plan", &MODULE, "plan", shop),
        part("module:shop-cli::bin_plan", &MODULE, "bin_plan", shop),
    ];
    let pages: Vec<String> = paths(&parts).into_iter().map(|(_, page)| page).collect();
    assert_eq!(
        pages,
        [
            "crate/shop-cli.md",
            "crate/shop-cli/binary-shop-cli.md",
            "crate/shop-cli/binary-plan.md",
            "crate/shop-cli/binary-+i+ndex.md",
            "crate/shop-cli/plan.md",
            "crate/shop-cli/bin_plan.md",
        ]
    );
}
