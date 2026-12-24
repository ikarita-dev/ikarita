use std::collections::HashSet;

pub(crate) use ikarita_model::repo_path::{
    at_or_below, below, file_name, folder_of, folders_below, in_folder, is_skipped, join,
};

/// The name of the file of a package.
pub(crate) const INIT: &str = "__init__.py";

/// True for a Python file by its name: the extension `py` or `pyw`, in
/// lowercase (32a).
pub(crate) fn is_python(path: &str) -> bool {
    file_name(path)
        .rsplit_once('.')
        .is_some_and(|(stem, end)| !stem.is_empty() && matches!(end, "py" | "pyw"))
}

/// True for a notebook of Jupyter (32g).
pub(crate) fn is_notebook(path: &str) -> bool {
    file_name(path)
        .strip_suffix(".ipynb")
        .is_some_and(|stem| !stem.is_empty())
}

/// True for a file with code: a module or a notebook.
pub(crate) fn is_code(path: &str) -> bool {
    is_python(path) || is_notebook(path)
}

/// The names of the files and the folders of the repository.
#[derive(Default)]
pub(crate) struct Repo<'r> {
    pub files: &'r [String],
    set: HashSet<&'r str>,
    /// Each folder that has a Python file at any depth.
    folders: HashSet<&'r str>,
}

impl<'r> Repo<'r> {
    pub(crate) fn new(files: &'r [String]) -> Self {
        let mut folders = HashSet::new();
        for path in files.iter().filter(|path| is_python(path)) {
            let mut folder = folder_of(path);
            while folders.insert(folder) && folder != "." {
                folder = folder_of(folder);
            }
        }
        Repo {
            files,
            set: files.iter().map(String::as_str).collect(),
            folders,
        }
    }

    pub(crate) fn has(&self, path: &str) -> bool {
        self.set.contains(path)
    }

    /// True for a folder with a Python file at any depth.
    pub(crate) fn has_python(&self, folder: &str) -> bool {
        self.folders.contains(folder)
    }

    /// True when a file is below the folder.
    pub(crate) fn has_folder(&self, folder: &str) -> bool {
        let start = format!("{folder}/");
        let at = self.files.partition_point(|path| *path < start);
        self.files
            .get(at)
            .is_some_and(|path| path.starts_with(&start))
    }

    /// True for a folder that Python imports as a regular package.
    pub(crate) fn is_package(&self, folder: &str) -> bool {
        self.has(&in_folder(folder, INIT))
    }
}

/// The folders from the folder up to the root folder.
pub(crate) fn upward(folder: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(folder), |folder| {
        (*folder != ".").then(|| folder_of(folder))
    })
}

#[cfg(test)]
mod tests {
    use super::{Repo, is_python, upward};

    #[test]
    fn a_code_file_has_the_extension_py() {
        assert!(is_python("shop/models.py"));
        assert!(is_python("run.pyw"));
        assert!(!is_python("shop/models.PY"));
        assert!(!is_python("shop/fast.pyi"));
        assert!(!is_python("shop/.py"));
    }

    #[test]
    fn the_folders_of_a_repository() {
        let files = ["a/b/c.py", "a/x.txt", "d/__init__.py", "e/f.txt"].map(str::to_owned);
        let repo = Repo::new(&files);
        assert!(repo.has_python("a/b") && repo.has_python("a") && repo.has_python("."));
        assert!(!repo.has_python("e") && repo.has_folder("e") && !repo.has_folder("a/b/c.py"));
        assert!(repo.is_package("d") && !repo.is_package("a"));
        assert_eq!(upward("a/b").collect::<Vec<_>>(), ["a/b", "a", "."]);
    }
}
