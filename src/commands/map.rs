//! `<name> map` (10b): writes the committed map of the working folder in
//! `docs/<name>/`, or with `--dry-run` only says what it would write. It
//! repairs the setup and checks the hooks first, and does the setup at
//! the first map (11b).

use ikarita_core::map_folder;
use ikarita_git::Side;
use ikarita_model::{Map, NAME};
use serde::Serialize;

use super::first_map::{first_setup, job_setup, raise, resolve_conflicts, skill_setup};
use super::{
    Run, SetupAction, file_line, part_counts, readme_path, readme_version_of_tree, stopped,
    warn_when_ignored,
};
use crate::compare::{Action, plan};
use crate::description_file::keep;
use crate::errors::ErrorMessage;
use crate::folder::{listed, on_disk};
use crate::messages::{
    foreign_file, map_file_case, map_folder_blocked, version_kept, write_failed,
};
use crate::output::{Warning, json_document};
use crate::repository::Repository;
use crate::settings::Settings;
use crate::setup::ci_job::job_path;
use crate::setup::{Report, repair};
use crate::version::stamp::stamp;
use crate::write::write;

#[derive(Serialize)]
struct FileAction<'a> {
    path: &'a str,
    action: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Counts {
    new: usize,
    changed: usize,
    deleted: usize,
    unchanged: usize,
    parts: usize,
    code_parts: usize,
    no_description: usize,
    /// True when `<name>.toml` has a template (D354): the words of the
    /// count line.
    #[serde(skip)]
    template: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MapResult<'a> {
    dry_run: bool,
    first: bool,
    folder: String,
    files: Vec<FileAction<'a>>,
    counts: Counts,
    setup: Vec<SetupAction>,
    hooks: &'static str,
    hooks_missing: Vec<String>,
    resolved_conflicts: bool,
    foreign: &'a [String],
    warnings: &'a [Warning],
    data: &'a Map,
}

/// Runs `map`. Gives the exit code.
///
/// # Errors
///
/// Each error of 10d that stops `map`; then no map file changed (D59).
pub fn map(
    run: &mut Run,
    (dry_run, no_skill, no_agents): (bool, bool, bool),
    json: bool,
) -> Result<i32, ErrorMessage> {
    let repository = Repository::open(run.folder, run.env)?;
    let root = &repository.root;
    let settings = Settings::load_noted(root, run.output)?;
    let listed = listed(root, &repository.paths);
    let map_version = readme_version_of_tree(root, &listed);
    let stamp = stamp(map_version.as_ref(), run.version, run.release)
        .map_err(|stop| stopped(stop, run.version))?;
    let (mut setup, mut hooks) = repair(&repository, run.env, run.output, !dry_run, Report::Short);
    // The entries of the description files follow their parts (29a).
    let tree = (&repository.tree(), Side::Working);
    let kept = keep(run, &repository, tree, &stamp.version)?;
    let first = std::fs::symlink_metadata(root.join(readme_path())).is_err();
    let folder = map_folder();
    let disk = on_disk(root).map_err(|error| write_failed(&folder, &error))?;
    let gitlinks = repository.gitlinks_in_docs()?;
    let files = &kept.files;
    let made = &kept.made;
    let plan = plan(root, files, &listed, &disk, &gitlinks)
        .map_err(|blocked| map_folder_blocked(&blocked))?;
    for path in &plan.foreign {
        run.output.warning(foreign_file(path));
    }
    for (alias, path) in &plan.aliases {
        run.output.warning(map_file_case(alias, path));
    }
    warn_when_ignored(&repository, files, run.output);
    let mut job_written = false;
    let mut resolved = false;
    let mut agents = Vec::new();
    if !dry_run {
        kept.write(&repository)?;
        write(root, &plan)?;
        if let Some(old) = &stamp.raised {
            // The CI job file is written also when only its version line
            // changed (D357).
            job_written = raise(&repository, run.version, old, run.output)?;
        }
        if let Some(old) = &stamp.kept {
            run.output.note(version_kept(old, run.version));
        }
    }
    if first {
        let done = first_setup(
            &repository,
            run.env,
            (run.version, run.release),
            &made.map,
            run.output,
            dry_run,
        );
        setup.extend(done.actions);
        hooks = done.hooks;
        job_written |= done.job_written && !dry_run;
    } else if stamp.adopted {
        // The first map of a release build after a build from source
        // (11c, "The builds").
        let written = job_setup(
            &repository,
            run.version,
            &made.map,
            run.output,
            dry_run,
            &mut setup,
        );
        job_written |= written && !dry_run;
    }
    if !dry_run {
        resolved = resolve_conflicts(&repository, files, run.output)?;
        // The block of AGENTS.md (D340).
        agents = crate::agents::blocks_at_map(
            root,
            run.env,
            (run.version, settings.template),
            no_agents,
            run.output,
        );
    }
    // The changed parts with no description (D341), only after a
    // template: before it, the count line names the command (D354).
    if settings.template.is_some() {
        crate::descriptions::note_since_head(
            &repository,
            &made.map,
            (Side::Working, settings.template),
            run.output,
        );
    }
    let count = |action: Action| {
        plan.actions
            .iter()
            .filter(|(_, other)| *other == action)
            .count()
    };
    let (parts, code_parts, no_description) = part_counts(&made.map);
    let counts = Counts {
        new: count(Action::New),
        changed: count(Action::Changed),
        deleted: count(Action::Deleted),
        unchanged: count(Action::Unchanged),
        parts,
        code_parts,
        no_description,
        template: settings.template.is_some(),
    };
    // The skill (15, D327), then the note of an installed skill that is
    // still of another version (10b, step 10).
    if !dry_run && !no_skill {
        skill_setup(run, first, &mut setup);
    }
    for notice in crate::skill::outdated(run.env, run.folder, run.version) {
        run.output.note(notice);
    }
    if json {
        let result = MapResult {
            dry_run,
            first,
            folder,
            files: plan
                .actions
                .iter()
                .map(|(path, action)| FileAction {
                    path,
                    action: action.word(),
                })
                .collect(),
            counts,
            setup,
            hooks: hooks.hooks,
            hooks_missing: hooks.missing,
            resolved_conflicts: resolved,
            foreign: &plan.foreign,
            warnings: run.output.warnings(),
            data: &made.map,
        };
        let text = json_document("map", &result);
        run.output.result(&text);
    } else {
        let shown = Shown {
            files: files.len(),
            dry_run,
            first,
            job_written,
            release: run.release,
            agents: &agents,
        };
        let text = text(&plan.actions, &counts, &shown);
        run.output.result(&text);
    }
    Ok(0)
}

/// What the text output of `map` shows besides the files and the counts.
struct Shown<'a> {
    files: usize,
    dry_run: bool,
    first: bool,
    /// The setup of the first map wrote the CI job file.
    job_written: bool,
    /// A release build: a build from source writes no CI job file.
    release: bool,
    /// The files where the command wrote the block for agents (D340).
    agents: &'a [&'static str],
}

/// The text output of `map` (10b, "The text output").
fn text(actions: &[(String, Action)], counts: &Counts, shown: &Shown<'_>) -> String {
    let Shown {
        files,
        dry_run,
        first,
        job_written,
        release,
        agents,
    } = *shown;
    let mut text = String::new();
    for (path, action) in actions {
        if *action != Action::Unchanged {
            text.push_str(&file_line(&format!("{:<9}", action.word()), path));
        }
    }
    let wrote = counts.new + counts.changed + counts.deleted > 0;
    let numbers = format!(
        "{} new, {} changed, {} deleted, {} unchanged.",
        counts.new, counts.changed, counts.deleted, counts.unchanged
    );
    let folder = map_folder();
    if dry_run {
        text.push_str(&format!("Nothing was written (--dry-run): {numbers}\n"));
    } else if wrote {
        text.push_str(&format!("Wrote the map in {folder}/: {numbers}\n"));
    } else {
        text.push_str(&format!(
            "The map in {folder}/ is current: {files} files, nothing to write.\n"
        ));
    }
    // `1 of 134 parts has`, `2 of 134 parts have` (10b, line 3).
    let verb = if counts.no_description == 1 {
        "has"
    } else {
        "have"
    };
    if counts.no_description != 0 && counts.template {
        text.push_str(&format!(
            "{} of {} parts {verb} no description in the code.\n",
            counts.no_description, counts.code_parts
        ));
    } else if counts.no_description != 0 {
        let them = if counts.no_description == 1 {
            "it"
        } else {
            "them"
        };
        text.push_str(&format!(
            "{} of {} parts {verb} no description. To let agents write {them}, run: {NAME} template\n",
            counts.no_description, counts.code_parts
        ));
    }
    if dry_run {
        if first {
            text.push_str("This repository has no map yet.");
            if crate::cli::listing::has_setup() && release {
                text.push_str(
                    " Without --dry-run, the command also installs the git hooks and writes the CI job file.",
                );
            } else if crate::cli::listing::has_setup() {
                text.push_str(" Without --dry-run, the command also installs the git hooks.");
            }
            text.push('\n');
        }
    } else {
        // One line names each file that the command wrote and that the
        // person commits: the map, the CI job file, the files of the
        // block for agents.
        let mut written = Vec::new();
        if wrote {
            written.push(format!("{folder}/"));
        }
        if job_written {
            written.push(job_path());
        }
        written.extend(agents.iter().map(|name| (*name).to_owned()));
        if let Some(list) = word_list(&written) {
            text.push_str(&format!("Commit {list} with the code.\n"));
        }
    }
    text
}

/// `a`, `a and b`, `a, b and c`; `None` for no name.
fn word_list(names: &[String]) -> Option<String> {
    let (last, rest) = names.split_last()?;
    Some(if rest.is_empty() {
        last.clone()
    } else {
        format!("{} and {last}", rest.join(", "))
    })
}
