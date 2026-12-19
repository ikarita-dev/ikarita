//! Where the description of each part comes from (27b, "Descriptions";
//! D405): a file from the doc comment of its own declaration, else of its
//! first top-level declaration, else from its first comment; a folder
//! from its namespace file; an App from its gemspec, its
//! `config/application.rb`, its `config.ru` or its entry file.

use ikarita_model::{Place, Text};

use crate::apps::App;
use crate::child::RbFiles;
use crate::index::path_name;
use crate::parse::{Doc, RbFile};
use crate::paths::{file_name, in_folder};

/// The key of a name: each segment in lowercase with no `_` (D407).
fn key(name: &str) -> String {
    name.split("::")
        .map(|s| {
            s.chars()
                .filter(|c| *c != '_')
                .collect::<String>()
                .to_ascii_lowercase()
        })
        .collect::<Vec<_>>()
        .join("::")
}

/// The text of a doc in a file.
pub(crate) fn text(path: &str, doc: &Doc) -> Text {
    Text {
        text: doc.text.clone(),
        place: Place::line(path, doc.first_line),
        last_line: doc.last_line,
    }
}

/// The description of a code file (27b, steps 2 to 4). The first
/// comment of the file counts only in a file with no `class` or
/// `module`: a script or `config.ru`. Above a class, a comment with an
/// empty line after it is no description, as in Go.
pub(crate) fn of_file(roots: &[String], path: &str, file: &RbFile) -> Option<Doc> {
    let own = path_name(roots, path).map(|segments| key(&segments.join("::")));
    let own = own.and_then(|own| file.decls.iter().find(|decl| key(&decl.name) == own));
    own.and_then(|decl| decl.doc.clone())
        .or_else(|| {
            file.decls
                .iter()
                .find(|decl| decl.top)
                .and_then(|decl| decl.doc.clone())
        })
        .or_else(|| file.decls.is_empty().then(|| file.doc.clone()).flatten())
}

/// The doc comment of a Rails app: above `module <App>` in
/// `config/application.rb`, else above its `class Application`.
pub(crate) fn of_rails(app: &App, files: &RbFiles) -> Option<Text> {
    let application = app.application.as_ref()?;
    let file = files.code(&application.path)?;
    let module = application.module.as_deref();
    let doc = file
        .decls
        .iter()
        .find(|decl| Some(decl.name.as_str()) == module)
        .and_then(|decl| decl.doc.as_ref())
        .or_else(|| {
            file.decls
                .iter()
                .find(|decl| decl.superclass.is_some() && decl.name.ends_with("Application"))
                .and_then(|decl| decl.doc.as_ref())
        })?;
    Some(text(&application.path, doc))
}

/// The entry files of an App whose description is the description of a
/// file, in their order (27b): `lib/<name>.rb` of a gem (a `-` in the
/// name also tries `lib/<a>/<b>.rb`); `main.rb`, `app.rb`, `<folder>.rb`,
/// then the same in `lib/`, for a Ruby program.
pub(crate) fn entry_files(app: &App, gem_name: Option<&str>, program: bool) -> Vec<String> {
    let lib = in_folder(&app.folder, "lib");
    if let Some(name) = gem_name {
        let mut list = vec![in_folder(&lib, &format!("{name}.rb"))];
        if name.contains('-') {
            list.push(in_folder(&lib, &format!("{}.rb", name.replace('-', "/"))));
        }
        return list;
    }
    if !program {
        return Vec::new();
    }
    let folder_name = if app.folder == "." {
        None
    } else {
        Some(format!("{}.rb", file_name(&app.folder)))
    };
    let names: Vec<String> = ["main.rb".to_owned(), "app.rb".to_owned()]
        .into_iter()
        .chain(folder_name)
        .collect();
    let mut list: Vec<String> = names.iter().map(|n| in_folder(&app.folder, n)).collect();
    list.extend(names.iter().map(|n| in_folder(&lib, n)));
    list
}

#[cfg(test)]
mod tests {
    use super::of_file;
    use crate::parse::RbParser;

    fn description(path: &str, source: &str) -> Option<String> {
        let file = RbParser::new().expect("parser").code(source);
        let roots = vec![
            "app/models".to_owned(),
            "app/services".to_owned(),
            "lib".to_owned(),
        ];
        of_file(&roots, path, &file).map(|doc| doc.text)
    }

    #[test]
    fn the_own_declaration_wins() {
        let text = "module Admin\n  # The admin report.\n  class Report\n  end\nend\n";
        assert_eq!(
            description("app/services/admin/report.rb", text).as_deref(),
            Some("The admin report.")
        );
        let compact =
            "# Helpers.\nmodule Helpers; end\n# The compact report.\nclass Admin::Report\nend\n";
        assert_eq!(
            description("app/services/admin/report.rb", compact).as_deref(),
            Some("The compact report.")
        );
    }

    #[test]
    fn else_the_first_top_level_declaration_then_the_file_comment() {
        let text = "# Admin tools.\nmodule Admin\n  class Report\n  end\nend\n";
        assert_eq!(
            description("app/services/admin/report.rb", text).as_deref(),
            Some("Admin tools.")
        );
        let script = "# Imports the prices.\n\nrequire \"csv\"\nputs 1\n";
        assert_eq!(
            description("lib/import.rb", script).as_deref(),
            Some("Imports the prices.")
        );
        assert_eq!(description("lib/none.rb", "class None\nend\n"), None);
        let gap = "# A comment with an empty line after it.\n\nclass Gap\nend\n";
        assert_eq!(description("lib/gap.rb", gap), None);
    }

    #[test]
    fn a_magic_comment_is_never_the_description() {
        let text = "# frozen_string_literal: true\n\n# One purchase of a customer.\nclass Order < ApplicationRecord\nend\n";
        assert_eq!(
            description("app/models/order.rb", text).as_deref(),
            Some("One purchase of a customer.")
        );
        let only = "# frozen_string_literal: true\n\nclass Order < ApplicationRecord\nend\n";
        assert_eq!(description("app/models/order.rb", only), None);
    }
}
