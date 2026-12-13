use std::cell::RefCell;

use super::*;
use crate::module_ids::ROOT;

thread_local! {
    /// The module paths of the crate of each test: a test runs on its own
    /// thread.
    static IDS: RefCell<ModuleIds> = RefCell::new(ModuleIds::default());
}

/// The number of a module path written with `::`.
fn id(path: &str) -> usize {
    IDS.with(|ids| {
        let mut ids = ids.borrow_mut();
        path.split("::")
            .fold(ROOT, |parent, name| ids.child(parent, name))
    })
}

fn parts_of(key: &CrateKey, targets: &[TargetModules]) -> ModuleParts {
    IDS.with(|ids| module_parts(key, &StableName::of_crate(key), &ids.borrow(), targets))
        .unwrap_or_default()
}

fn file_module(path: &str, file: &str, holder: &str) -> Occurrence {
    Occurrence {
        module: id(path),
        code: Place::file(file),
        span: None,
        file: Some(file.to_owned()),
        holder: holder.to_owned(),
        folder: None,
        description: None,
    }
}

fn inline_module(path: &str, holder: &str, line: u32) -> Occurrence {
    Occurrence {
        module: id(path),
        code: Place::line(holder, line),
        span: Some(Span {
            path: holder.to_owned(),
            first_line: line,
            last_line: line + 1,
        }),
        file: None,
        holder: holder.to_owned(),
        folder: None,
        description: None,
    }
}

fn target(name: &str, occurrences: Vec<Occurrence>) -> TargetModules {
    TargetModules {
        name: name.to_owned(),
        occurrences,
    }
}

fn parts(targets: &[TargetModules]) -> Vec<(String, String, Vec<String>)> {
    let key = CrateKey::new("shop-cli");
    let made = parts_of(&key, targets).parts;
    made.into_iter()
        .map(|part| {
            let parent = part.parent.map(|name| name.to_string()).unwrap_or_default();
            (part.name.to_string(), parent, part.own_files)
        })
        .collect()
}

fn name(text: &str) -> String {
    text.to_owned()
}

#[test]
fn the_case_of_rust_lib_and_bins() {
    let lib = target(
        "shop-cli",
        vec![
            file_module("args", "src/args.rs", "src/lib.rs"),
            file_module("cli", "src/cli.rs", "src/lib.rs"),
            file_module("plan", "src/plan.rs", "src/lib.rs"),
        ],
    );
    let main = target(
        "shop-cli",
        vec![
            file_module("cli", "src/cli.rs", "src/main.rs"),
            file_module("commands", "src/commands.rs", "src/main.rs"),
        ],
    );
    let migrate = target(
        "shop-migrate",
        vec![
            file_module("plan", "src/bin/plan.rs", "src/bin/shop-migrate.rs"),
            file_module("plan::steps", "src/bin/plan/steps.rs", "src/bin/plan.rs"),
        ],
    );
    let made = parts(&[lib, main, migrate]);
    let names: Vec<&str> = made.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "module:shop-cli::args",
            "module:shop-cli::cli",
            "module:shop-cli::plan",
            "module:shop-cli::commands",
            "module:shop-cli~shop-migrate::plan",
            "module:shop-cli~shop-migrate::plan::steps",
        ]
    );
    assert_eq!(made[5].1, "module:shop-cli~shop-migrate::plan");
    assert_eq!(made[3].1, "crate:shop-cli");
}

#[test]
fn two_items_with_one_path_in_one_target_are_one_part_with_both_files() {
    let mut second = file_module("imp", "src/imp_windows.rs", "src/lib.rs");
    second.description = Some(Text {
        text: "Windows.".to_owned(),
        place: Place::line("src/imp_windows.rs", 1),
        last_line: 1,
    });
    let lib = target(
        "shop-os",
        vec![
            file_module("imp", "src/imp_unix.rs", "src/lib.rs"),
            file_module("imp::sys", "src/sys_unix.rs", "src/imp_unix.rs"),
            second,
            file_module("imp::sys", "src/sys_windows.rs", "src/imp_windows.rs"),
        ],
    );
    let key = CrateKey::new("shop-os");
    let made = parts_of(&key, &[lib]).parts;
    assert_eq!(made.len(), 2);
    assert_eq!(made[0].own_files, ["src/imp_unix.rs", "src/imp_windows.rs"]);
    assert_eq!(made[0].code, Place::file("src/imp_unix.rs"));
    assert_eq!(
        made[0].doc_comment.as_ref().map(|text| text.text.as_str()),
        Some("Windows.")
    );
    assert_eq!(made[1].own_files, ["src/sys_unix.rs", "src/sys_windows.rs"]);
}

#[test]
fn an_inline_module_in_a_file_in_common_is_one_part() {
    let lib = target(
        "shop-cli",
        vec![
            file_module("cli", "src/cli.rs", "src/lib.rs"),
            inline_module("cli::flags", "src/cli.rs", 3),
            inline_module("local", "src/lib.rs", 9),
        ],
    );
    let main = target(
        "shop-cli",
        vec![
            file_module("cli", "src/cli.rs", "src/main.rs"),
            inline_module("cli::flags", "src/cli.rs", 3),
            inline_module("local", "src/main.rs", 4),
        ],
    );
    let made = parts(&[lib, main]);
    let names: Vec<String> = made.into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(
        names,
        [
            name("module:shop-cli::cli"),
            name("module:shop-cli::cli::flags"),
            name("module:shop-cli::local"),
            name("module:shop-cli~shop-cli::local"),
        ]
    );
}

#[test]
fn a_bin_only_crate_renames_the_module_of_its_later_target() {
    let alpha = target(
        "alpha",
        vec![file_module("cli", "src/bin/cli.rs", "src/bin/alpha.rs")],
    );
    let zeta = target(
        "zeta",
        vec![file_module(
            "cli",
            "src/bin/zeta/cli.rs",
            "src/bin/zeta/main.rs",
        )],
    );
    let made = parts(&[alpha, zeta]);
    let names: Vec<String> = made.into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(
        names,
        [
            name("module:shop-cli::cli"),
            name("module:shop-cli~zeta::cli")
        ]
    );
}

/// A library with `mod imp;` (`imp_unix.rs`), and a binary with the two
/// `cfg` items of `imp`: one shares `imp_unix.rs` with the library.
fn cfg_case(unix_first: bool) -> Vec<(String, Vec<String>)> {
    let lib = target(
        "c",
        vec![file_module("imp", "src/imp_unix.rs", "src/lib.rs")],
    );
    let unix = file_module("imp", "src/imp_unix.rs", "src/main.rs");
    let windows = file_module("imp", "src/imp_windows.rs", "src/main.rs");
    let items = if unix_first {
        vec![unix, windows]
    } else {
        vec![windows, unix]
    };
    let key = CrateKey::new("c");
    let made = parts_of(&key, &[lib, target("c", items)]);
    made.parts
        .into_iter()
        .map(|part| (part.name.to_string(), part.own_files))
        .collect()
}

#[test]
fn the_cfg_items_of_a_later_target_join_in_both_orders() {
    let one = vec![(
        "module:c::imp".to_owned(),
        vec![
            "src/imp_unix.rs".to_owned(),
            "src/imp_windows.rs".to_owned(),
        ],
    )];
    assert_eq!(cfg_case(true), one);
    assert_eq!(cfg_case(false), one);
}
