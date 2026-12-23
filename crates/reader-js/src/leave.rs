//! What is left out of an App by the path of a file (19b, "What is left
//! out", "By a name of a folder" and "By the name of a file"; D203,
//! D223). The rules by the text of a file are in the parse child.

use ikarita_model::LeftOutReason;

use crate::paths::{file_name, folders_below};

/// The folders that are left out at any depth, compared in lowercase.
const FOLDERS: &[(LeftOutReason, &[&str])] = &[
    (
        LeftOutReason::ThirdParty,
        &[
            "vendor",
            "vendors",
            "third_party",
            "third-party",
            "node_modules",
            "target",
        ],
    ),
    (
        LeftOutReason::Tests,
        &[
            "test",
            "tests",
            "__tests__",
            "__mocks__",
            "__fixtures__",
            "__snapshots__",
            "fixtures",
            "testdata",
            "e2e",
            "cypress",
            "playwright",
        ],
    ),
    (
        LeftOutReason::Benchmarks,
        &["bench", "benches", "benchmark", "benchmarks", "perf"],
    ),
    (LeftOutReason::Examples, &["example", "examples"]),
    (LeftOutReason::Stories, &["stories", "__stories__"]),
    (LeftOutReason::Built, &["dist", "coverage"]),
    (LeftOutReason::Generated, &["generated", "__generated__"]),
    (LeftOutReason::Scripts, &["migrations", "seeds"]),
];

/// The folders before which `script` and `scripts` are code of a page.
const PAGE_FOLDERS: [&str; 6] = ["src", "app", "public", "static", "assets", "www"];

/// Where a code file is, for the rules of its path.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place<'a> {
    /// The App folder; for a file of no App, the folder of its nearest
    /// `package.json`, else the root folder.
    pub base: &'a str,
    /// True in a plain website: its `scripts` folder is code of its pages.
    pub website: bool,
    /// True when a configuration file here is left out: the file is
    /// directly in the App folder, or in the folder of a holder of tools.
    pub configuration: bool,
}

/// The reason of a folder name: each rule that holds at any depth.
fn folder_reason(name: &str) -> Option<LeftOutReason> {
    if name.starts_with('.') {
        return Some(LeftOutReason::ThirdParty);
    }
    if name.starts_with("e2e-") {
        return Some(LeftOutReason::Tests);
    }
    FOLDERS
        .iter()
        .find(|(_, names)| names.contains(&name))
        .map(|(reason, _)| *reason)
}

/// True when the folder name is left out at any depth (19b), so that a
/// `package.json` in it is no candidate (19a).
pub(crate) fn is_left_out_folder(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    folder_reason(&lower).is_some() || matches!(lower.as_str(), "script" | "scripts")
}

/// The reason why a code file is left out by its path, or `None`.
pub(crate) fn by_path(path: &str, place: Place<'_>) -> Option<LeftOutReason> {
    by_folder(path, place).or_else(|| by_name(file_name(path), place.configuration))
}

/// The reason of the folders of a path, for each file.
pub(crate) fn by_folder(path: &str, place: Place<'_>) -> Option<LeftOutReason> {
    let above = folders_above(place.base, path);
    for name in above {
        if let Some(reason) = folder_reason(&name.to_ascii_lowercase()) {
            return Some(reason);
        }
    }
    let below = folders_below(place.base, path);
    for (at, name) in below.iter().enumerate() {
        let lower = name.to_ascii_lowercase();
        if let Some(reason) = folder_reason(&lower) {
            return Some(reason);
        }
        if at == 0 && matches!(lower.as_str(), "build" | "out") {
            return Some(LeftOutReason::Built);
        }
        let page_code = below[..at]
            .iter()
            .any(|before| PAGE_FOLDERS.contains(&before.to_ascii_lowercase().as_str()));
        if matches!(lower.as_str(), "script" | "scripts") && !page_code && !place.website {
            return Some(LeftOutReason::Scripts);
        }
    }
    None
}

/// The names of the folders above `base` that hold the path.
fn folders_above<'a>(base: &'a str, path: &str) -> Vec<&'a str> {
    if base == "." || !crate::paths::at_or_below(base, path) {
        return Vec::new();
    }
    base.split('/').collect()
}

/// The reason of the name of a file (19b, "By the name of a file").
pub(crate) fn by_name(name: &str, configuration: bool) -> Option<LeftOutReason> {
    let lower = name.to_ascii_lowercase();
    let pieces: Vec<&str> = lower.split('.').collect();
    let extension = *pieces.last()?;
    if pieces.len() >= 3
        && pieces[pieces.len() - 2] == "d"
        && matches!(extension, "ts" | "mts" | "cts")
    {
        return Some(LeftOutReason::Types);
    }
    let marker = (pieces.len() >= 3).then(|| pieces[pieces.len() - 2]);
    let reason = match marker {
        Some("test" | "spec" | "e2e" | "cy" | "test-d") => Some(LeftOutReason::Tests),
        Some("bench") => Some(LeftOutReason::Benchmarks),
        Some("stories" | "story") => Some(LeftOutReason::Stories),
        Some("min") => Some(LeftOutReason::Minified),
        Some("gen" | "generated") => Some(LeftOutReason::Generated),
        Some("config" | "conf" | "setup" | "workspace") if configuration => {
            Some(LeftOutReason::Configuration)
        }
        _ => None,
    };
    if reason.is_some() {
        return reason;
    }
    let stem = (pieces.len() == 2).then(|| pieces[0]);
    let tool = matches!(stem, Some("gulpfile" | "gruntfile")) || lower == "webpack.mix.js";
    (configuration && tool).then_some(LeftOutReason::Configuration)
}

/// True for the reasons whose file an import of kept code brings back
/// (19b, "An import brings a file back").
pub(crate) fn comes_back(reason: LeftOutReason) -> bool {
    matches!(
        reason,
        LeftOutReason::Generated | LeftOutReason::Scripts | LeftOutReason::Configuration
    )
}

#[cfg(test)]
mod tests;
