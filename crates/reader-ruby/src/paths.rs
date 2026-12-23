//! The paths of the repository (27a, "Rules for the whole reader"), and the code files of Ruby.

pub(crate) use ikarita_model::repo_path::{
    at_or_below, below, file_name, folder_of, folders_below, in_folder, is_skipped, join,
};

/// True for a Ruby file by its name: the extension `rb`, in lowercase
/// (27a). The executables of a gem are code files too (27b).
pub(crate) fn is_rb(path: &str) -> bool {
    file_name(path)
        .rsplit_once('.')
        .is_some_and(|(stem, extension)| !stem.is_empty() && extension == "rb")
}

#[cfg(test)]
mod tests {
    use super::is_rb;

    #[test]
    fn a_code_file_has_the_extension_rb_in_lowercase() {
        assert!(is_rb("app/models/order.rb"));
        assert!(!is_rb("app/models/order.RB"));
        assert!(!is_rb("Gemfile"));
        assert!(!is_rb("lib/.rb"));
    }
}
