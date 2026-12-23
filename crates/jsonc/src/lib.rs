//! The parser of JSON and JSONC of the readers (06a, "The parse"; 19a):
//! JSON with `//` and `/* */` comments and a trailing comma, into a tree
//! of values with the line of each key and of each value. The Wrangler
//! reader and the TypeScript and JavaScript reader use it; the Wrangler
//! reader also makes the same tree from TOML. `yaml` reads the small part
//! of YAML that a schedule file and a route file use, and `inflect` has the
//! English plural and singular rules (D586).

#![forbid(unsafe_code)]

pub mod inflect;
mod json;
mod tree;
pub mod yaml;

pub use json::{DEPTH, comments, parse};
pub use tree::{Lines, Member, Node, ParseError, Value};
