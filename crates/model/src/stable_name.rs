//! The stable names of the parts (02d, D34): the grammar, the crate key,
//! the folders. The tool never takes a stable name apart: it only makes
//! one, compares two for equality and sorts them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::kind::PartKind;
use crate::values::StoreKind;

/// The stable name of a part. The order is the byte order of its text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StableName(String);

/// A folder of the repository, in the form of 02d: `.` for the root, else
/// a relative path with `/` between the names and no `.` or `..` name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Folder(String);

/// The key of a crate: its package name, and its folder when another
/// crate of the repository has the same package name (02d).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CrateKey {
    package: String,
    folder: Option<Folder>,
}

/// The qualifier of a data store (02d): a folder, or the `script_name`
/// of a Durable Object.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Qualifier {
    Folder(Folder),
    Script(String),
}

/// A value that cannot be in a stable name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameError {
    /// A module name needs at least one segment.
    EmptyModulePath,
    /// A segment of a module path is empty.
    EmptySegment,
    /// The text is not a folder in the form of 02d.
    BadFolder(String),
    /// The text is not a script name that a stable name can hold: it is
    /// empty, or it has `/`, `:`, `@` or `~`.
    BadScriptName(String),
}

impl fmt::Display for NameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NameError::EmptyModulePath => formatter.write_str("a module path has no segment"),
            NameError::EmptySegment => formatter.write_str("a module path has an empty segment"),
            NameError::BadScriptName(text) => {
                write!(
                    formatter,
                    "{text:?} cannot be the script name of a stable name"
                )
            }
            NameError::BadFolder(text) => {
                write!(formatter, "{text:?} is not a folder of the repository")
            }
        }
    }
}

impl std::error::Error for NameError {}

impl StableName {
    /// The text of the stable name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Takes a text that is already a stable name, for example from the
    /// map data. The text is not checked against the grammar.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        StableName(text.to_owned())
    }

    /// `crate:<crate key>`.
    #[must_use]
    pub fn of_crate(key: &CrateKey) -> Self {
        StableName(format!("crate:{key}"))
    }

    /// True for the name of a crate: its folders have no fixed names, so only
    /// the ways of its requests say what they are for.
    #[must_use]
    pub fn is_crate(&self) -> bool {
        self.0.starts_with("crate:")
    }

    /// True for the name of a module: its place is its own file, also when it
    /// has other ones in it.
    #[must_use]
    pub fn is_module(&self) -> bool {
        self.0.starts_with("module:")
    }

    /// `module:<crate key>[~<target>]::<segment>(::<segment>)*`. A
    /// leading `r#` of a segment is removed. `target` is the name of a
    /// later `bin` target only in the case of rule 6 of 02d.
    ///
    /// # Errors
    ///
    /// `EmptyModulePath` with no segment, `EmptySegment` for an empty one.
    pub fn of_module(
        key: &CrateKey,
        target: Option<&str>,
        path: &[&str],
    ) -> Result<Self, NameError> {
        if path.is_empty() {
            return Err(NameError::EmptyModulePath);
        }
        let mut text = format!("module:{key}");
        if let Some(target) = target {
            text.push('~');
            text.push_str(target);
        }
        for segment in path {
            let segment = segment.strip_prefix("r#").unwrap_or(segment);
            if segment.is_empty() {
                return Err(NameError::EmptySegment);
            }
            text.push_str("::");
            text.push_str(segment);
        }
        Ok(StableName(text))
    }

    /// True for the name of a Go module: its packages have no fixed names, so
    /// only the ways of its requests say what they are for.
    #[must_use]
    pub fn is_go_module(&self) -> bool {
        self.0.starts_with("go-module:")
    }

    /// True for the name of an App of Python: its folders are packages with any
    /// name, so only the ways of its requests say what they are for.
    #[must_use]
    pub fn is_python_app(&self) -> bool {
        self.0.starts_with("python-app:")
    }

    /// True for the name of a Go package: one part for all files of a folder.
    #[must_use]
    pub fn is_go_package(&self) -> bool {
        self.0.starts_with("go-package:")
    }

    /// `go-module:<folder of go.mod>`.
    #[must_use]
    pub fn of_go_module(folder: &Folder) -> Self {
        StableName(format!("go-module:{folder}"))
    }

    /// `go-package:<folder of the package>`.
    #[must_use]
    pub fn of_go_package(folder: &Folder) -> Self {
        StableName(format!("go-package:{folder}"))
    }

    /// `<kind>:<path>`: the stable name of a part of each later kind
    /// (02d). `path` is a folder or a file of the repository.
    ///
    /// # Errors
    ///
    /// `BadFolder` when the path is not in the form of 02d.
    pub fn of_path(kind: &PartKind, path: &str) -> Result<Self, NameError> {
        let path = Folder::new(path)?;
        Ok(StableName(format!("{}:{path}", kind.value)))
    }

    /// The text after the first `:`, the key of the part in its kind.
    #[must_use]
    pub fn key(&self) -> &str {
        self.0.split_once(':').map_or(&self.0, |(_, key)| key)
    }

    /// True when the key is a path of the repository, as in each stable
    /// name but the names of v0 that hold a name: a crate, a module and a
    /// data store of a Wrangler file (02d).
    #[must_use]
    pub fn key_is_path(&self) -> bool {
        let kind = self.0.split_once(':').map_or("", |(kind, _)| kind);
        !matches!(kind, "crate" | "module") && StoreKind::from_text(kind).is_none()
    }

    /// `<kind>:<label>`, or `<kind>:<label>@<qualifier>` (02d, 06b).
    #[must_use]
    pub fn of_store(kind: StoreKind, label: &str, qualifier: Option<Qualifier>) -> Self {
        match qualifier {
            Some(qualifier) => StableName(format!("{kind}:{label}@{qualifier}")),
            None => StableName(format!("{kind}:{label}")),
        }
    }
}

impl Qualifier {
    /// The qualifier of a `script_name`.
    ///
    /// # Errors
    ///
    /// `BadScriptName` for an empty name, or a name with `/`, `:`, `@` or
    /// `~`.
    pub fn script(name: &str) -> Result<Self, NameError> {
        if name.is_empty() || name.contains(['/', ':', '@', '~']) {
            Err(NameError::BadScriptName(name.to_owned()))
        } else {
            Ok(Qualifier::Script(name.to_owned()))
        }
    }
}

impl fmt::Display for Qualifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Qualifier::Folder(folder) => folder.fmt(formatter),
            Qualifier::Script(name) => formatter.write_str(name),
        }
    }
}

impl fmt::Display for StableName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Folder {
    /// The root folder of the repository, `.`.
    #[must_use]
    pub fn root() -> Self {
        Folder(".".to_owned())
    }

    /// A folder from its text.
    ///
    /// # Errors
    ///
    /// `BadFolder` when the text is not `.` and not a relative path with
    /// `/` between non-empty names, with no `.`, `..` or `\`.
    pub fn new(text: &str) -> Result<Self, NameError> {
        if text == "." || crate::path::is_relative_path(text) {
            Ok(Folder(text.to_owned()))
        } else {
            Err(NameError::BadFolder(text.to_owned()))
        }
    }

    /// The text of the folder.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Folder {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl CrateKey {
    /// The key of a crate whose package name is unique in the repository.
    #[must_use]
    pub fn new(package: &str) -> Self {
        CrateKey {
            package: package.to_owned(),
            folder: None,
        }
    }

    /// The key of a crate whose package name another crate also has: the
    /// package name and the folder of its `Cargo.toml`.
    #[must_use]
    pub fn with_folder(package: &str, folder: Folder) -> Self {
        CrateKey {
            package: package.to_owned(),
            folder: Some(folder),
        }
    }
}

impl fmt::Display for CrateKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.folder {
            Some(folder) => write!(formatter, "{}@{folder}", self.package),
            None => formatter.write_str(&self.package),
        }
    }
}

#[cfg(test)]
mod tests;
