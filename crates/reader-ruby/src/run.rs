//! One run of the reader before its facts: the Apps, their words, the
//! plan of each code file, the parse of the kept files and the files
//! that a `require` brings back (27b). An App with no kept code file and
//! no `config.ru` is no App (27a), and the run is made again without it;
//! each file is parsed one time.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{LeftOutReason, ReaderError};

use crate::apps::{self, Apps};
use crate::child::{Kind, RbFiles, Read};
use crate::deps::{Dependency, dependencies};
use crate::keep::{self, Code, Plan};
use crate::paths::at_or_below;
use crate::require::{Found, resolve};
use crate::word::{self, Words};

/// One `require` that reaches a file of the repository, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reached {
    pub from: String,
    /// The file, or `None` for a file that the repository does not hold.
    pub to: Option<String>,
    pub line: u32,
}

/// The state of a run after its last round.
pub(crate) struct Run {
    pub apps: Apps,
    pub words: Vec<Words>,
    pub plan: BTreeMap<String, Code>,
    pub kept: BTreeSet<String>,
    /// The code files of no App, outside the dropped App folders.
    pub loose: BTreeSet<String>,
    pub deps: Vec<Vec<Dependency>>,
    pub requires: Vec<Reached>,
}

/// The run of the reader on a repository.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read; `Internal` when a parse child
/// fails.
pub(crate) fn run(repo: &[String], files: &mut RbFiles) -> Result<Run, ReaderError> {
    let mut apps = apps::find(repo, files)?;
    let mut dropped: Vec<String> = Vec::new();
    loop {
        let words = word::words(repo, &apps, files)?;
        let (mut plan, loose) = keep::plan(repo, &apps, &words);
        let deps = dependencies(&apps);
        let mut kept: BTreeSet<String> = plan
            .iter()
            .filter(|(_, code)| code.plan == Plan::Kept)
            .map(|(path, _)| path.clone())
            .collect();
        // The kept files go to the parse child many in each request, in
        // the order of the queue (D490); a file that a `require` brings
        // back is read alone below.
        files.read_all(&kept, Kind::Code)?;
        let mut queue = kept.clone();
        let mut requires = Vec::new();
        while let Some(path) = queue.pop_first() {
            let at = plan[&path].app;
            let file = match files.read(&path, Kind::Code)? {
                Read::Minified => Err(LeftOutReason::Minified),
                Read::Code {
                    generated: true, ..
                } => Err(LeftOutReason::Generated),
                Read::Code { file, .. } => Ok(file.requires.clone()),
                _ => Ok(Vec::new()),
            };
            let list = match file {
                Ok(list) => list,
                Err(reason) => {
                    kept.remove(&path);
                    plan.insert(
                        path.clone(),
                        Code {
                            app: at,
                            plan: Plan::Left(reason),
                        },
                    );
                    continue;
                }
            };
            let to_deps: Vec<usize> = deps[at].iter().map(|d| d.to).collect();
            for require in &list {
                let to = match resolve(repo, &apps, words[at].word, at, &to_deps, &path, require) {
                    Found::File(to) => to,
                    Found::Missing => {
                        requires.push(Reached {
                            from: path.clone(),
                            to: None,
                            line: require.line,
                        });
                        continue;
                    }
                    Found::Outside => continue,
                };
                let comes_back = match plan.get(&to) {
                    Some(code) => match code.plan {
                        Plan::Kept => false,
                        Plan::Left(LeftOutReason::Tests) => continue,
                        Plan::Left(_) | Plan::Outside => true,
                    },
                    None => continue,
                };
                if comes_back {
                    let app = plan[&to].app;
                    plan.insert(
                        to.clone(),
                        Code {
                            app,
                            plan: Plan::Kept,
                        },
                    );
                    kept.insert(to.clone());
                    queue.insert(to.clone());
                }
                requires.push(Reached {
                    from: path.clone(),
                    to: Some(to),
                    line: require.line,
                });
            }
        }
        let empty: BTreeSet<usize> = (0..apps.list.len())
            .filter(|at| {
                apps.list[*at].rackup.is_none() && !kept.iter().any(|path| plan[path].app == *at)
            })
            .collect();
        if empty.is_empty() {
            let loose = loose
                .into_iter()
                .filter(|path| !dropped.iter().any(|folder| at_or_below(folder, path)))
                .collect();
            return Ok(Run {
                apps,
                words,
                plan,
                kept,
                loose,
                deps,
                requires,
            });
        }
        dropped.extend(empty.iter().map(|at| apps.list[*at].folder.clone()));
        let list = apps
            .list
            .iter()
            .enumerate()
            .filter(|(at, _)| !empty.contains(at))
            .map(|(_, app)| app.clone())
            .collect();
        apps = Apps::with(list, &apps);
    }
}
