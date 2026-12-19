//! The fixed list of readers (16a, 03a, D75): the core gets it as an
//! argument, so it does not depend on a reader. Each build step of a
//! reader adds its reader here, in reader order.

use ikarita_model::Reader;
use ikarita_reader_js::Custom;

/// Each reader of the tool, in reader order: `rust`, `go`, `wrangler`,
/// `js`, `ruby`; `js` with the custom description template of the tree
/// (D353), if any.
pub fn readers(custom: Option<Custom>) -> Vec<Box<dyn Reader>> {
    vec![
        Box::new(ikarita_reader_rust::RustReader),
        Box::new(ikarita_reader_go::GoReader),
        Box::new(ikarita_reader_wrangler::WranglerReader),
        Box::new(ikarita_reader_js::JsReader::with_custom(custom)),
        Box::new(ikarita_reader_ruby::RubyReader),
    ]
}
