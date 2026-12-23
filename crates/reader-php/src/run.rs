use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{LeftOutReason, ReaderError};

use crate::apps::{self, Apps};
use crate::child::{PhpFiles, Read};
use crate::keep::{self, Code, Plan};
use crate::paths::{at_or_below, is_php};
use crate::require::{Found, resolve};
use crate::services::config_files;

/// One `require` that reaches a code file of the repository, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reached {
    pub from: String,
    /// The file and if it is exact, or `None` for a file that the
    /// repository does not hold.
    pub to: Option<(String, bool)>,
    /// The path as the code writes it.
    pub written: String,
    pub line: u32,
}

/// The state of a run after its last round.
pub(crate) struct Run {
    pub apps: Apps,
    pub plan: BTreeMap<String, Code>,
    pub kept: BTreeSet<String>,
    /// The code files of no App, outside the dropped App folders.
    pub loose: BTreeSet<String>,
    pub requires: Vec<Reached>,
}

/// The run of the reader before its facts: the Apps, the plan of each code
/// file, the parse of the kept files, and the files that a `require` brings
/// back (31b). An App that keeps no code file is no App (31a), and the run
/// is made again without it; each file is parsed one time.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read; `Internal` when a parse child
/// fails.
pub(crate) fn run(repo: &[String], files: &mut PhpFiles) -> Result<Run, ReaderError> {
    let mut apps = apps::find(repo, files)?;
    let mut dropped: Vec<String> = Vec::new();
    loop {
        let (mut plan, loose) = keep::plan(repo, &apps, files)?;
        let (kept, requires) = keep_files(repo, &apps, &mut plan, files)?;
        let used: BTreeSet<usize> = kept.iter().map(|path| plan[path].app).collect();
        if used.len() == apps.list.len() {
            let loose = loose
                .into_iter()
                .filter(|path| !dropped.iter().any(|folder| at_or_below(folder, path)))
                .collect();
            let run = Run {
                apps,
                plan,
                kept,
                loose,
                requires,
            };
            // The configuration files are no parts; their settings and
            // variables are read as data (31c).
            for at in 0..run.apps.list.len() {
                files.read_all(config_files(repo, &run, at).filter(|path| is_php(path)))?;
            }
            return Ok(run);
        }
        let (stay, empty): (Vec<_>, Vec<_>) = apps
            .list
            .iter()
            .cloned()
            .enumerate()
            .partition(|(at, _)| used.contains(at));
        dropped.extend(empty.into_iter().map(|(_, app)| app.folder));
        apps = Apps::with(stay.into_iter().map(|(_, app)| app).collect(), &apps);
    }
}

type Kept = (BTreeSet<String>, Vec<Reached>);

/// Parses the kept files, round by round: a `require` can bring back a file
/// that the plan left out, unless it is a test.
fn keep_files(
    repo: &[String],
    apps: &Apps,
    plan: &mut BTreeMap<String, Code>,
    files: &mut PhpFiles,
) -> Result<Kept, ReaderError> {
    let mut kept = BTreeSet::new();
    let mut requires = Vec::new();
    let mut round: BTreeSet<String> = plan
        .iter()
        .filter(|(_, code)| code.plan == Plan::Kept)
        .map(|(path, _)| path.clone())
        .collect();
    while !round.is_empty() {
        files.read_all(&round)?;
        let mut next = BTreeSet::new();
        for path in round {
            let list = match files.reply(&path) {
                Some(Read::Code {
                    generated: true, ..
                }) => {
                    if let Some(code) = plan.get_mut(&path) {
                        code.plan = Plan::Left(LeftOutReason::Generated);
                    }
                    continue;
                }
                Some(Read::Code { file, .. }) => file.requires.as_slice(),
                _ => &[],
            };
            for require in list {
                let to = match resolve(repo, &apps.list[plan[&path].app], &path, require) {
                    Found::File { path, exact } => Some((path, exact)),
                    Found::Missing => None,
                    Found::Outside => continue,
                };
                if let Some((to, _)) = &to {
                    let Some(code) = plan.get_mut(to) else {
                        continue;
                    };
                    match code.plan {
                        Plan::Kept => {}
                        Plan::Left(
                            LeftOutReason::Tests
                            | LeftOutReason::Generated
                            | LeftOutReason::ThirdParty,
                        ) => continue,
                        Plan::Left(_) | Plan::Outside => {
                            code.plan = Plan::Kept;
                            next.insert(to.clone());
                        }
                    }
                }
                requires.push(Reached {
                    from: path.clone(),
                    to,
                    written: require.path.clone(),
                    line: require.line,
                });
            }
            kept.insert(path);
        }
        round = next;
    }
    Ok((kept, requires))
}
