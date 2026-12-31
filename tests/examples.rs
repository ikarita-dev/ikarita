//! The example repositories (03b, 16b): each folder of
//! `testdata/examples/` is run as `ikarita map` runs it, with no git, two
//! times, and compared with its expected files. With
//! `IKARITA_UPDATE_EXAMPLES=1` the test writes each result over its
//! expected file that exists, and with `=new` also each expected file that
//! does not exist yet.

/// The modules of this test, in the folder `tests/examples/`.
mod examples {
    pub mod by_hand;
    mod circles;
    pub mod committed;
    pub mod extra;
    pub mod fleet;
    pub mod folders;
    pub mod frameworks;
    pub mod harness;
    pub mod level_lines;
    pub mod limits;
    #[path = "../commands/long_form.rs"]
    pub mod long_form;
    pub mod order_of_requests;
    pub mod packages;
    pub mod places;
    pub mod request;
    pub mod request_go;
    mod request_js;
    mod request_laravel;
    pub mod request_php;
    mod request_python;
    pub mod request_rust;
    pub mod shop;
    pub mod shop_join;
    pub mod shop_levels;
    pub mod shop_pages;
    pub mod texts;
    pub mod tree_list;
    pub mod watch;
    pub mod way_js;
}

use examples::harness;

use std::path::Path;

use ikarita_model::Reader;

#[test]
fn each_example_gives_its_expected_files() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let variable = std::env::var("IKARITA_UPDATE_EXAMPLES").ok();
    let update = harness::Update::from_variable(variable.as_deref());
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let run = harness::Run {
        readers: &readers,
        update,
    };
    let failures = harness::check_folder(&folder, &run);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
