//! The words of the known folders of Rails (27b, D425) and the base
//! classes of a Rails app that get no line (27c, D424).

use ikarita_model::FolderWord;

/// The word of each known folder of a Rails app or engine, from its App
/// folder. The word says the kind of the folder, never what it does: the
/// reader makes no description from a name (D52).
const FOLDERS: [(&str, &str); 10] = [
    ("app/models", "Rails models"),
    ("app/controllers", "Rails controllers"),
    ("app/views", "Rails views"),
    ("app/helpers", "view helpers"),
    ("app/jobs", "Rails jobs"),
    ("app/mailers", "Rails mailers"),
    ("app/channels", "Rails channels"),
    ("app/components", "view components"),
    ("app/models/concerns", "Rails concerns"),
    ("app/controllers/concerns", "Rails concerns"),
];

/// The word of a folder of a Rails app, from the App folder; `None` for
/// a folder that Rails does not name.
pub(crate) fn folder_word(app: &str, folder: &str) -> Option<&'static str> {
    let rest = if app == "." {
        folder
    } else {
        folder.strip_prefix(app)?.strip_prefix('/')?
    };
    FOLDERS
        .iter()
        .find(|(path, _)| *path == rest)
        .map(|(_, word)| *word)
}

/// The word of each known folder of a Rails app or engine in its App
/// folder, for a folder that another reader gives (D431).
pub(crate) fn folder_words(app: &str) -> Vec<FolderWord> {
    FOLDERS
        .iter()
        .map(|(path, word)| FolderWord {
            folder: if app == "." {
                (*path).to_owned()
            } else {
                format!("{app}/{path}")
            },
            word: (*word).to_owned(),
        })
        .collect()
}

/// True for a constant name of a base class of the app itself:
/// `ApplicationRecord`, `ApplicationController`, `ApplicationJob`,
/// `ApplicationMailer`, `ApplicationCable::Connection` and
/// `ApplicationCable::Channel`, also inside the module of an engine.
pub(crate) fn is_app_base(name: &str) -> bool {
    let mut pieces = name.rsplit("::");
    let last = pieces.next().unwrap_or(name);
    let own = last
        .strip_prefix("Application")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()));
    let cable =
        matches!(last, "Connection" | "Channel") && pieces.next() == Some("ApplicationCable");
    own || cable
}

#[cfg(test)]
mod tests {
    use super::{folder_word, is_app_base};

    #[test]
    fn the_known_folders_of_rails_have_their_word() {
        assert_eq!(folder_word(".", "app/models"), Some("Rails models"));
        assert_eq!(folder_word("gems/a", "gems/a/app/jobs"), Some("Rails jobs"));
        assert_eq!(
            folder_word(".", "app/controllers/concerns"),
            Some("Rails concerns")
        );
        assert_eq!(folder_word(".", "app/services"), None);
        assert_eq!(folder_word(".", "app"), None);
        assert_eq!(folder_word("web", "app/models"), None);
    }

    #[test]
    fn only_the_base_classes_of_the_app_have_no_line() {
        for name in [
            "ApplicationRecord",
            "ApplicationController",
            "::ApplicationJob",
            "Accounts::ApplicationController",
            "ApplicationCable::Connection",
            "ApplicationCable::Channel",
        ] {
            assert!(is_app_base(name), "{name}");
        }
        for name in [
            "Application",
            "ApplicationsController",
            "Order",
            "Admin::Channel",
        ] {
            assert!(!is_app_base(name), "{name}");
        }
    }
}
