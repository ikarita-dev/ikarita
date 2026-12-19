//! The file of a `require` line (27c, "require_relative, require and
//! autoload"): `require_relative` from the folder of the file, `require`
//! from the load folders of the App, `load` from the App folder.

use crate::apps::Apps;
use crate::parse::{Require, RequireKind};
use crate::paths::{folder_of, in_folder, join};
use crate::word::{is_gem, is_rails};

/// What a `require` reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Found {
    /// A file of the repository.
    File(String),
    /// A `require_relative` or `load` of a file that the repository does
    /// not hold.
    Missing,
    /// A gem or the standard library: no relation, no entry.
    Outside,
}

/// The file of one `require` of the file `from` of the App `at`. `deps`
/// are the Apps of the repository that the App names (27c).
pub(crate) fn resolve(
    repo: &[String],
    apps: &Apps,
    word: &str,
    at: usize,
    deps: &[usize],
    from: &str,
    require: &Require,
) -> Found {
    let has = |path: &String| repo.binary_search(path).is_ok();
    let folder = &apps.list[at].folder;
    match require.kind {
        RequireKind::Relative | RequireKind::Load => {
            let base = if require.kind == RequireKind::Relative {
                folder_of(from)
            } else {
                folder
            };
            let Some(path) = join(base, &require.name) else {
                return Found::Missing;
            };
            [path.clone(), format!("{path}.rb")]
                .into_iter()
                .find(|path| has(path))
                .map_or(Found::Missing, Found::File)
        }
        RequireKind::Require => {
            if require.name.starts_with('/') {
                return Found::Outside;
            }
            let mut folders = vec![in_folder(folder, "lib")];
            folders.extend(deps.iter().map(|d| in_folder(&apps.list[*d].folder, "lib")));
            if !is_rails(word) && !is_gem(word) {
                folders.push(folder.clone());
            }
            let name = if require.name.ends_with(".rb") {
                require.name.clone()
            } else {
                format!("{}.rb", require.name)
            };
            folders
                .iter()
                .filter_map(|folder| join(folder, &name))
                .find(|path| has(path))
                .map_or(Found::Outside, Found::File)
        }
    }
}
