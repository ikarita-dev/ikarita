//! `<name> check` (10b): compares the committed map with the map that the
//! code gives, byte for byte, and writes nothing in the working folder.
//! It repairs the setup and checks the hooks first (11b). With a base
//! commit, it also fails when a part that the change touches has no
//! description (D342, `check_descriptions`).

use ikarita_core::map_folder;
use ikarita_model::NAME;
use serde::Serialize;

use super::check_descriptions::{Descriptions, base_of, check_descriptions, mode_of};
use super::{
    Run, SetupAction, file_line, map_of_tree, readme_path, readme_version_of_tree, stopped,
};
use crate::code_tree::CodeTree;
use crate::compare::{Group, case_aliases, groups};
use crate::description_file::{EntryFiles, warn_orphans};
use crate::errors::ErrorMessage;
use crate::folder::{Kind, listed};
use crate::ignored::{leave_out_ignore_file, warn_when_ignored};
use crate::messages::{manifests_unread, map_file_case, map_older};
use crate::output::{Output, Warning, json_document};
use crate::repository::Repository;
use crate::settings::Settings;
use crate::setup::{Report, repair};
use crate::version::MapVersion;
use crate::version::stamp::stamp;

#[derive(Serialize)]
struct VersionPair<'a> {
    map: Option<&'a str>,
    tool: &'a str,
}

#[derive(Serialize)]
struct FileGroup<'a> {
    path: &'a str,
    group: &'static str,
}

#[derive(Default, Serialize)]
struct Counts {
    same: usize,
    different: usize,
    missing: usize,
    extra: usize,
    foreign: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckResult<'a> {
    current: bool,
    no_map: bool,
    folder: String,
    version: VersionPair<'a>,
    files: Vec<FileGroup<'a>>,
    counts: Counts,
    setup: Vec<SetupAction>,
    hooks: &'static str,
    hooks_missing: Vec<String>,
    descriptions: &'a Descriptions,
    warnings: &'a [Warning],
}

/// Runs `check`. Gives the exit code: 0 when the map is current and the
/// rule of the descriptions passes, else 1. `options` are the values of
/// `--base` and `--descriptions`.
///
/// # Errors
///
/// Each error of 10d that stops `check`: then it does not know if the map
/// is current (exit 2).
pub fn check(
    run: &mut Run,
    options: (Option<&str>, Option<&str>),
    json: bool,
) -> Result<i32, ErrorMessage> {
    let base = base_of(options.0, run.env);
    let repository = Repository::open(run.folder, run.env)?;
    let settings = Settings::load_noted(&repository.root, run.output)?;
    let mode = mode_of(options.1, run.env, settings.required)?;
    let (setup, hooks) = repair(&repository, run.env, run.output, true, Report::Short);
    let root = &repository.root;
    let listed = listed(root, &repository.paths);
    let readme = readme_path();
    let map_version = readme_version_of_tree(root, &listed);
    let mut different = Vec::new();
    // A build from source keeps an older version, so for it the map is
    // not older (11c, "The builds").
    let stamp = stamp(map_version.as_ref(), run.version, run.release)
        .map_err(|stop| stopped(stop, run.version))?;
    if let Some(map) = &stamp.raised {
        run.output.note(map_older(map, run.version));
        different.push(readme.clone());
    }
    let code = CodeTree::working(&repository);
    let (made, mut files) = map_of_tree(&code, run, &stamp.version)?;
    leave_out_ignore_file(&repository, &mut files);
    let (all, notes) = EntryFiles::load(root, &repository.paths)?;
    for note in notes {
        run.output.note(note);
    }
    if !warn_orphans(&all, &made, &code, run.output) {
        for warning in manifests_unread(&made.unread) {
            run.output.warning(warning);
        }
    }
    warn_when_ignored(&repository, &files, run.output);
    run.warn_from_files(&made.from_files);
    let map_paths: Vec<String> = files
        .iter()
        .map(|file| format!("{}/{}", map_folder(), file.path))
        .collect();
    for (alias, path) in case_aliases(root, &map_paths, &listed) {
        run.output.warning(map_file_case(&alias, &path));
    }
    // A temporary file of the tool counts as a file of the tool: `map`
    // deletes it, so `check` reports it as `extra`.
    let no_map = !listed
        .iter()
        .any(|file| file.path == readme || matches!(file.kind, Kind::Own | Kind::Temporary));
    let (found, same) = if no_map {
        let all = files
            .iter()
            .map(|file| (format!("{}/{}", map_folder(), file.path), Group::Missing))
            .collect();
        (all, 0)
    } else {
        groups(root, &files, &listed, &different)
    };
    let mut counts = Counts {
        same,
        ..Counts::default()
    };
    for (_, group) in &found {
        match group {
            Group::Different => counts.different += 1,
            Group::Missing => counts.missing += 1,
            Group::Extra => counts.extra += 1,
            Group::Foreign => counts.foreign += 1,
        }
    }
    let current = found.is_empty();
    let descriptions = check_descriptions(
        &repository,
        &made.map,
        (base.as_deref(), mode, settings.required),
        run.env,
        run.output,
    )?;
    if json {
        let result = CheckResult {
            current,
            no_map,
            folder: map_folder(),
            version: VersionPair {
                map: map_version.as_ref().and_then(MapVersion::exact),
                tool: run.version,
            },
            files: found
                .iter()
                .map(|(path, group)| FileGroup {
                    path,
                    group: group.word(),
                })
                .collect(),
            counts,
            setup,
            hooks: hooks.hooks,
            hooks_missing: hooks.missing,
            descriptions: &descriptions,
            warnings: run.output.warnings(),
        };
        let text = json_document("check", &result);
        run.output.result(&text);
    } else {
        let mut text = text(run.output, &found, &counts, files.len(), no_map);
        text.push_str(&super::check_descriptions::text(&descriptions));
        run.output.result(&text);
    }
    Ok(if current && !descriptions.fails() {
        0
    } else {
        1
    })
}

/// The text output of `check` (10b, "The text output").
fn text(
    output: &Output,
    found: &[(String, Group)],
    counts: &Counts,
    files: usize,
    no_map: bool,
) -> String {
    let folder = map_folder();
    let again = format!("Run \"{NAME} map\" and commit the result.\n");
    if no_map {
        return format!("This repository has no map yet (no {folder}/README.md).\n{again}");
    }
    if found.is_empty() {
        return format!("The map in {folder}/ is current: {files} files.\n");
    }
    let mut text = String::new();
    for (path, group) in found {
        text.push_str(&file_line(&output.group_word(group.word()), path));
    }
    text.push_str(&format!(
        "The map in {folder}/ is not the map of the code: {} different, {} missing, {} extra, {} foreign.\n",
        counts.different, counts.missing, counts.extra, counts.foreign
    ));
    if counts.foreign != 0 {
        text.push_str(&format!(
            "Move each foreign file out of {folder}/: {NAME} owns this folder.\n"
        ));
    }
    text.push_str(&again);
    text
}
