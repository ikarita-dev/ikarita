//! Where and how to write the description of a part, in one short
//! sentence for each kind of each reader (D328, `15`). The skill gives
//! the whole rule of each language.

use ikarita_model::Part;

/// The rule of the part: where its description goes, in the comment form
/// of its language.
#[must_use]
pub fn rule_of(part: &Part) -> String {
    let rule = match part.kind.as_str() {
        "crate" => "write a //! comment at the top of the file, or a description in its Cargo.toml",
        "module" if part.span.is_some() => "write //! lines first in the braces of its mod item",
        "module" | "binary" => "write a //! comment at the top of the file",
        "go-package" => {
            "write a comment that starts with \"// Package <name>\" directly above the package line, in one file of the package (best doc.go)"
        }
        "go-module" => {
            "write the package comment of the Go package in the folder of go.mod (best in doc.go)"
        }
        "js-app" if part.code.path.rsplit('/').next() == Some("package.json") => {
            "write a \"description\" in the package.json, or // lines at the top of its entry file"
        }
        "js-app" => "write // lines at the top of its entry file",
        "js-file" => "write // lines at the top of the file, with an empty line after them",
        _ => "write the doc comment of its language at the top of the file",
    };
    format!("{rule}.")
}
