use super::*;

fn files(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn inline(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn the_examples_of_04b() {
    let tree = files(&[
        "src/orders/mod.rs",
        "src/routes/orders.rs",
        "src/routes/admin/users.rs",
        "src/a/c.rs",
    ]);
    let lib = FileContext::root("src/lib.rs");
    assert_eq!(
        module_file(&lib, &[], "orders", None, &tree),
        Some("src/orders/mod.rs".to_owned())
    );
    let routes = FileContext::module("src/routes.rs", false);
    assert_eq!(
        module_file(&routes, &[], "orders", None, &tree),
        Some("src/routes/orders.rs".to_owned())
    );
    assert_eq!(
        module_file(&routes, &inline(&["admin"]), "users", None, &tree),
        Some("src/routes/admin/users.rs".to_owned())
    );
    let b = FileContext::module("src/a/b.rs", false);
    assert_eq!(
        module_file(&b, &[], "c", Some("c.rs"), &tree),
        Some("src/a/c.rs".to_owned())
    );
}

#[test]
fn x_rs_wins_over_x_mod_rs() {
    let tree = files(&["src/stock.rs", "src/stock/mod.rs"]);
    let lib = FileContext::root("src/lib.rs");
    assert_eq!(
        module_file(&lib, &[], "stock", None, &tree),
        Some("src/stock.rs".to_owned())
    );
}

#[test]
fn the_module_folder_of_mod_rs_and_of_a_path_file_is_its_folder() {
    assert_eq!(
        FileContext::module("src/a/mod.rs", false).module_folder,
        "src/a"
    );
    assert_eq!(
        FileContext::module("src/a/x.rs", true).module_folder,
        "src/a"
    );
    assert_eq!(
        FileContext::module("src/a/x.rs", false).module_folder,
        "src/a/x"
    );
    assert_eq!(FileContext::root("main.rs").module_folder, "");
    assert_eq!(
        FileContext::root("src/bin/tool.rs").module_folder,
        "src/bin"
    );
}

#[test]
fn a_path_inside_an_inline_module_starts_at_its_folder() {
    let tree = files(&["src/extra/helper.rs", "src/tools/helper.rs", "src/x/y/z.rs"]);
    let lib = FileContext::root("src/lib.rs");
    assert_eq!(
        module_file(&lib, &inline(&["extra"]), "helper", None, &tree),
        Some("src/extra/helper.rs".to_owned())
    );
    assert_eq!(
        module_file(&lib, &inline(&["tools"]), "h", Some("helper.rs"), &tree),
        Some("src/tools/helper.rs".to_owned())
    );
    assert_eq!(
        module_file(&lib, &inline(&["x", "y"]), "z", None, &tree),
        Some("src/x/y/z.rs".to_owned())
    );
}

#[test]
fn dots_are_removed_and_a_path_out_of_the_tree_gives_no_file() {
    let tree = files(&["shared/common.rs", "src/a.rs"]);
    let lib = FileContext::root("src/lib.rs");
    assert_eq!(
        module_file(&lib, &[], "common", Some("../shared/./common.rs"), &tree),
        Some("shared/common.rs".to_owned())
    );
    assert_eq!(
        module_file(&lib, &[], "out", Some("../../x.rs"), &tree),
        None
    );
    assert_eq!(
        module_file(&lib, &[], "abs", Some("/src/a.rs"), &tree),
        None
    );
    assert_eq!(module_file(&lib, &[], "missing", None, &tree), None);
    assert_eq!(module_file(&lib, &[], "p", Some("missing.rs"), &tree), None);
}
