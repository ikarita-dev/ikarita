//! Where and how to write the description of a part, in one short
//! sentence for each kind of each reader (D328, `15`). The skill gives
//! the whole rule of each language.

use ikarita_model::Part;

/// The rule of the part: where its description goes, in the comment form
/// of its language, as one sentence. A JavaScript or TypeScript part
/// follows the template of `<name>.toml` (D352, D354).
#[must_use]
pub fn rule_of(part: &Part) -> String {
    let settings = crate::messages::settings_file();
    match part.kind.as_str() {
        "crate" => "Write a //! comment at the top of the file, or a description in its Cargo.toml.".to_owned(),
        "module" if part.span.is_some() => "Write a //! comment at the top of the module.".to_owned(),
        "module" | "binary" => "Write a //! comment at the top of the file.".to_owned(),
        "go-package" => "Write a comment that starts with \"// Package <name>\" directly above the package line, in one file of the package (best doc.go).".to_owned(),
        "go-module" => "Write the package comment of the Go package in the folder of go.mod (best in doc.go).".to_owned(),
        "js-app" if part.code.path.rsplit('/').next() == Some("package.json") => format!(
            "Write a \"description\" in the package.json, or write it at the top of its entry file, as {settings} says."
        ),
        "js-app" => format!("Write it at the top of its entry file, as {settings} says."),
        "js-file" => format!("Write it at the top of the file, as {settings} says."),
        _ => "Write the doc comment of its language at the top of the file.".to_owned(),
    }
}
