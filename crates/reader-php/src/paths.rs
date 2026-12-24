pub(crate) use ikarita_model::repo_path::{
    at_or_below, below, file_name, folder_of, folders_below, in_folder, is_skipped, join,
};

/// True for a PHP file by its name: the extension `php`, in lowercase, and
/// no Blade template (31a).
pub(crate) fn is_php(path: &str) -> bool {
    file_name(path)
        .strip_suffix(".php")
        .is_some_and(|stem| !stem.is_empty() && !stem.ends_with(".blade"))
}

#[cfg(test)]
mod tests {
    use super::is_php;

    #[test]
    fn a_code_file_has_the_extension_php_and_is_no_blade_file() {
        assert!(is_php("app/Models/Order.php"));
        assert!(!is_php("app/Models/Order.PHP"));
        assert!(!is_php("resources/views/order.blade.php"));
        assert!(!is_php("lib/.php"));
        assert!(!is_php("a.phtml"));
    }
}
