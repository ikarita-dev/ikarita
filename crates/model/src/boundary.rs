//! The reader boundary (03a): what a reader receives (`Tree`), what it
//! gives back (`Facts`), and the trait `Reader`. The shapes of `Place`,
//! `Span`, `Text`, `Fact`, `EntryPoint`, `Page` and `NotLookedFor` are
//! those of the map data.
//!
//! A reader gives its lists in the order of 03a: a text in byte order, a
//! machine value in the order of its table in the model; `Facts::sort`
//! puts them in that order. The core sorts each list
//! again.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::kind::{Kind, PartKind};
use crate::map::{EntryPoint, Fact, NotLookedFor, Page, Place, Span, Text};
use crate::package::{PackageFact, RunsFact, VariableFact};
use crate::parse::ParseServer;
use crate::runner::{CommandRunner, ReaderError};
use crate::stable_name::{Folder, StableName};
use crate::values::{FactKind, Form, LeftOutReason, Output, ReaderId, Role, SharedNameType};

/// A reader: the code that reads one type of thing in a repository and
/// gives facts to the core (03a, D74, D76). The core runs the readers at
/// the same time, each on its own thread.
pub trait Reader: Send + Sync {
    /// The identifier of the reader: `rust`, `go`, `wrangler` or `js`.
    fn id(&self) -> ReaderId;

    /// Each kind of the parts that the reader gives, with its role, its form
    /// and its word (02a, D204).
    fn kinds(&self) -> &'static [PartKind];

    /// True when the list has a file that the reader reads. It gets only
    /// the list: it reads no file and runs no command.
    fn recognises(&self, files: &[String]) -> bool;

    /// Reads the tree and gives its facts.
    ///
    /// # Errors
    ///
    /// An error that stops the tool (03a).
    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError>;

    /// The side of the reader in a parse child (03e, "The parse child"):
    /// the tool starts itself as a child and serves the requests of the
    /// reader with it. `None` for a reader that parses no file.
    fn parse_server(&self) -> Option<Box<dyn ParseServer>> {
        None
    }
}

/// One tree for the readers: its absolute root folder and its files,
/// relative to the root, sorted in byte order, with no duplicate (03a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    pub root: PathBuf,
    pub files: Vec<String>,
}

/// The facts of one reader.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub parts: Vec<PartFact>,
    pub uses: Vec<UsesFact>,
    /// The files of tests, examples, benchmarks and build scripts that
    /// the reader knows (02b).
    pub not_owned: Vec<String>,
    pub not_looked_for: Vec<NotLookedFor>,
    /// The folders that a Worker serves (19d): the core joins each one to
    /// the parts of their paths.
    pub served: Vec<ServedFact>,
    /// The packages of the catalog that the parts declare or use (21a).
    pub packages: Vec<PackageFact>,
    /// The environment variables that the parts read (21a).
    pub variables: Vec<VariableFact>,
    /// The code that each job runs (21c).
    pub runs: Vec<RunsFact>,
}

/// One fact `served-folder` (19d): a "uses" with two paths in place of
/// stable names, because the reader does not know the parts of the other
/// readers. The core finds the parts (07e).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ServedFact {
    /// The `main` of the Worker: a file of the repository, in the tree or
    /// not (a file that a build writes).
    pub from_path: String,
    /// The served folder.
    pub to_path: String,
    /// The key of the folder in the Wrangler file.
    pub place: Place,
    /// The folder as the file writes it.
    pub name: String,
}

/// One part as a reader gives it. Each field that `Part` also has has its
/// meaning (02a, 02b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartFact {
    pub name: StableName,
    pub kind: Kind,
    pub role: Role,
    pub form: Form,
    /// The word of the language (D32).
    pub word: String,
    pub label: String,
    pub parent: Option<StableName>,
    pub outputs: Vec<Output>,
    /// The raw text, without the comment markers; the core makes it
    /// uniform and cuts the first sentence.
    pub doc_comment: Option<Text>,
    pub manifest_description: Option<Text>,
    pub facts: Vec<Fact>,
    pub tags: Vec<String>,
    pub entry_points: Vec<EntryPoint>,
    pub pages: Vec<Page>,
    pub code: Place,
    pub span: Option<Span>,
    /// The files that the part claims for itself (02b).
    pub own_files: Vec<String>,
    /// The folder of the part, or `None` for a part with no folder (02b).
    pub folder: Option<Folder>,
    /// True when the code names the folder, for example by a `mod` line:
    /// then the folder is read also when it has the name of a skipped
    /// folder (03a).
    pub folder_is_declared: bool,
    pub shared_names: Vec<PartSharedName>,
    /// For an App: the number of its files that the map leaves out, for
    /// each reason (19b, D203).
    pub left_out: Vec<(LeftOutReason, u32)>,
}

/// One fact "uses" (02b, 03a). The core merges the facts into relations.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UsesFact {
    pub from: StableName,
    /// The used part: a stable name, or a shared name of a part of a
    /// different reader (D78). Exactly one of the two, by construction.
    pub target: UsesTarget,
    pub fact: FactKind,
    /// The name of the item of `found`: the queue of `consumes`, the
    /// handler or the route of `runs` (21c); `None` for each other fact.
    pub name: Option<String>,
    pub place: Place,
}

/// The `to` or the `toName` of a `UsesFact`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum UsesTarget {
    /// `to`: a part of the same reader.
    Part(StableName),
    /// `toName`: the shared name of a part of a different reader.
    Shared(SharedName),
}

/// A shared name in a `UsesFact` (03a, D78).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SharedName {
    pub name_type: SharedNameType,
    pub kind: Kind,
    pub name: String,
}

/// A shared name on a part, with the place that declares it (03a).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PartSharedName {
    pub name_type: SharedNameType,
    pub kind: Kind,
    pub name: String,
    pub place: Place,
}

impl PartFact {
    /// A part with its name, kind, label and place in the code, and each
    /// other field null or empty.
    #[must_use]
    pub fn new(name: StableName, kind: &PartKind, label: &str, code: Place) -> Self {
        PartFact {
            name,
            kind: Kind::from(kind),
            role: kind.role,
            form: kind.form,
            word: kind.word.to_owned(),
            label: label.to_owned(),
            parent: None,
            outputs: Vec::new(),
            doc_comment: None,
            manifest_description: None,
            facts: Vec::new(),
            tags: Vec::new(),
            entry_points: Vec::new(),
            pages: Vec::new(),
            code,
            span: None,
            own_files: Vec::new(),
            folder: None,
            folder_is_declared: false,
            shared_names: Vec::new(),
            left_out: Vec::new(),
        }
    }

    /// Puts each list of the part in the order of 03a, with no equal
    /// items.
    pub fn sort(&mut self) {
        sort_unique(&mut self.outputs);
        sort_unique(&mut self.facts);
        sort_unique(&mut self.tags);
        sort_unique(&mut self.entry_points);
        sort_unique(&mut self.pages);
        sort_unique(&mut self.own_files);
        sort_unique(&mut self.shared_names);
        sort_unique(&mut self.left_out);
    }
}

fn sort_unique<T: Ord>(list: &mut Vec<T>) {
    list.sort();
    list.dedup();
}

impl Facts {
    /// Puts each list in the order of 03a. It removes only equal items:
    /// keeping the lowest line for each (from, to or toName, fact, file)
    /// is a rule of the reader (02b), not of this sort. Two parts with the
    /// same stable name both stay, so that `check_unique_names` can still
    /// find them.
    pub fn sort(&mut self) {
        for part in &mut self.parts {
            part.sort();
        }
        self.parts.sort_by(|a, b| a.name.cmp(&b.name));
        sort_unique(&mut self.uses);
        sort_unique(&mut self.not_owned);
        sort_unique(&mut self.not_looked_for);
        sort_unique(&mut self.served);
        sort_unique(&mut self.packages);
        sort_unique(&mut self.variables);
        sort_unique(&mut self.runs);
    }

    /// Checks that each stable name is unique (02d).
    ///
    /// # Errors
    ///
    /// `SameStableName` for the first name in byte order that two parts
    /// have, with the places of the parts in the code, in order.
    pub fn check_unique_names(&self) -> Result<(), ReaderError> {
        let mut places: HashMap<&StableName, Vec<Place>> = HashMap::new();
        for part in &self.parts {
            places
                .entry(&part.name)
                .or_default()
                .push(part.code.clone());
        }
        let first = places
            .into_iter()
            .filter(|(_, places)| places.len() > 1)
            .min_by(|a, b| a.0.cmp(b.0));
        match first {
            None => Ok(()),
            Some((name, mut places)) => {
                places.sort();
                Err(ReaderError::SameStableName {
                    name: name.clone(),
                    places,
                })
            }
        }
    }
}

/// The order of the target of a `UsesFact` (03a): a stable name before
/// each shared name; the stable names in byte order; the shared names in
/// the order of `SharedName`.
impl Ord for UsesTarget {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (UsesTarget::Part(a), UsesTarget::Part(b)) => a.cmp(b),
            (UsesTarget::Part(_), UsesTarget::Shared(_)) => Ordering::Less,
            (UsesTarget::Shared(_), UsesTarget::Part(_)) => Ordering::Greater,
            (UsesTarget::Shared(a), UsesTarget::Shared(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for UsesTarget {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// By type, then by kind and name in byte order.
impl Ord for SharedName {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.name_type, &self.kind, &self.name).cmp(&(other.name_type, &other.kind, &other.name))
    }
}

impl PartialOrd for SharedName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The order of `uses` (03a): by `from`, then the target, then `fact` in
/// the order of its table in the spec, then the place (path, then line,
/// null first), then the name.
impl Ord for UsesFact {
    fn cmp(&self, other: &Self) -> Ordering {
        self.from
            .cmp(&other.from)
            .then_with(|| self.target.cmp(&other.target))
            .then_with(|| self.fact.cmp(&other.fact))
            .then_with(|| self.place.cmp(&other.place))
            .then_with(|| self.name.cmp(&other.name))
    }
}

impl PartialOrd for UsesFact {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The order of `sharedNames` (03a): by kind, name, place path and place line; the type decides last.
impl Ord for PartSharedName {
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.kind, &self.name, &self.place, self.name_type).cmp(&(
            &other.kind,
            &other.name,
            &other.place,
            other.name_type,
        ))
    }
}

impl PartialOrd for PartSharedName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests;
