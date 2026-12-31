//! The reader boundary (03a): what a reader receives (`Tree`), what it
//! gives back (`Facts`), and the trait `Reader`. The shapes of `Place`,
//! `Span`, `Text`, `Fact`, `EntryPoint`, `Page` and `NotLookedFor` are
//! those of the map data.
//!
//! A reader gives its lists in the order of 03a: a text in byte order, a
//! machine value in the order of its table in the model; `Facts::sort`
//! puts them in that order. The core sorts each list
//! again.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::address::{
    AddressFact, ListenFact, LocalCallFact, PathCallFact, RouteFact, VarAddressFact,
};
use crate::comments::Comments;
use crate::description::Text;
use crate::folder_part::{ReadFact, ServedFact, ShownFact};
use crate::kind::{Kind, PartKind};
use crate::map::{EntryPoint, Fact, NotLookedFor, Page, Place, Span};
use crate::package::{PackageFact, RunsFact, VariableFact, WorkerMainFact};
use crate::parse::ParseServer;
use crate::request_path::{
    AskFact, GapFact, ImportUse, NotFollowed, RouteStart, StepFact, WayInFact, WayLimits,
};
use crate::runner::{CommandRunner, ReaderError};
use crate::stable_name::{Folder, StableName};
use crate::table_use::{FunctionLines, FunctionsTo, ModelTable, OpenQuery, TableFact, TableMade};
use crate::values::{
    FactKind, Form, LeftOutReason, Output, ReaderId, Role, SharedNameType, Station,
};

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

    /// True for a file whose comments the reader can find (29a, D595).
    fn finds_comments(&self, _path: &str) -> bool {
        false
    }

    /// The comments of a text of `unix_text`, from its parse; `None` for a
    /// file that does not parse or that passes a limit of the reader: its
    /// hash is then the hash of its bytes.
    fn comments(&self, _path: &str, _text: &str) -> Option<Comments> {
        None
    }
}

/// One tree for the readers: its absolute root folder and its files,
/// relative to the root, sorted in byte order, with no duplicate (03a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    pub root: PathBuf,
    pub files: Vec<String>,
    /// The path of each submodule in the index, checked out or not, sorted:
    /// its code is in another repository (39d).
    pub submodules: Vec<String>,
}

/// The facts of one reader.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub parts: Vec<PartFact>,
    pub uses: Vec<UsesFact>,
    /// The files of tests, examples, benchmarks and build scripts that
    /// the reader knows (02b).
    pub not_owned: Vec<String>,
    /// The reason of each file that the reader leaves out (33a, D750),
    /// also of the other files in a folder that it leaves out by its name.
    pub left: Vec<(String, LeftOutReason)>,
    pub not_looked_for: Vec<NotLookedFor>,
    /// The folders that a Worker or a program serves (19d, 28a): the core
    /// joins each one to the parts of their paths, or makes the static
    /// folder.
    pub served: Vec<ServedFact>,
    /// The packages of the catalog that the parts declare or use (21a).
    pub packages: Vec<PackageFact>,
    /// The environment variables that the parts read (21a).
    pub variables: Vec<VariableFact>,
    /// The tables that the code of a request can read or write (33d).
    pub tables: Vec<TableFact>,
    /// The tables of the models (33f).
    pub model_tables: Vec<ModelTable>,
    /// The places in the code that say which table there is, and that read
    /// nothing: they are in `tables` too (33i).
    pub schemas: Vec<Place>,
    /// The places where a file only names a type of the database code, and
    /// asks nothing: the relation stays, and no picture says that it asks
    /// (33i).
    pub only_types: Vec<Place>,
    /// The queries of a request whose table the code does not name (35a).
    pub open_queries: Vec<OpenQuery>,
    /// Where the code makes the tables of `tables` (36b).
    pub tables_made: Vec<TableMade>,
    /// Each table that the SQL of the code makes, also with no request.
    pub all_tables: Vec<String>,
    /// Where the code sets up a sign-in library (33g).
    pub sign_ins: Vec<Place>,
    /// The exported functions of a file that a sign-in uses, by the file that
    /// they reach (33g).
    pub functions_to: Vec<FunctionsTo>,
    /// The lines and the names of the functions that a request can pass
    /// (35a).
    pub functions: Vec<FunctionLines>,
    /// The code that each job runs (21c).
    pub runs: Vec<RunsFact>,
    /// The `main` of each scope of each Wrangler file (07e, D361).
    pub mains: Vec<WorkerMainFact>,
    /// The addresses of the code (22a).
    pub addresses: Vec<AddressFact>,
    /// The calls of a website to a path of its own site (22c).
    pub path_calls: Vec<PathCallFact>,
    /// The hosts of the routes of a Wrangler file (22a).
    pub routes: Vec<RouteFact>,
    /// The addresses of the variables of a Wrangler file (22a).
    pub var_addresses: Vec<VarAddressFact>,
    /// The Apps that only build the code of an App of another reader, for
    /// example the browser code of a Rails app (27a, D423): the core puts
    /// their parts inside that App.
    pub joins: Vec<StableName>,
    /// The Apps that take the Apps of `joins` of the other readers at or
    /// below their folder (27a, D423).
    pub hosts: Vec<StableName>,
    /// The words that an App of `hosts` gives the known folders inside it
    /// (27b, D431): a folder of a joined App takes the word.
    pub folder_words: Vec<FolderWord>,
    /// The Apps that start a program of their own in the folder of an App
    /// of another reader (27a, D440): the core makes each one a part
    /// inside the App of `hosts` with the same folder.
    pub inside: Vec<StableName>,
    /// The local addresses of the code and the ports of the programs
    /// (27c, D441).
    pub local_calls: Vec<LocalCallFact>,
    pub listens: Vec<ListenFact>,
    /// The paths of the files and folders that the code reads (28a,
    /// D541): the core finds the folder of each one.
    pub reads: Vec<ReadFact>,
    /// The pages in the folder of another reader (33b).
    pub shown: Vec<ShownFact>,
    /// The path of each request, for the addresses to check (33b).
    pub starts: Vec<RouteStart>,
    /// The ways in that the reader is sure of (33k); with none, the way in is
    /// the file of the most routes.
    pub ways_in: Vec<WayInFact>,
    pub steps: Vec<StepFact>,
    /// The code with its own way that the way of an address asks (35c).
    pub asks: Vec<AskFact>,
    pub gaps: Vec<GapFact>,
    pub import_uses: Vec<ImportUse>,
    /// The ways of a request that the steps leave out (33b).
    pub not_followed: Vec<NotFollowed>,
    /// What the way of an address leaves out (35a); none when the reader does
    /// not follow one address.
    pub way_limits: Option<WayLimits>,
    /// True when the steps say what the code can reach, and not what each
    /// request does (33c, D835).
    pub can_reach: bool,
    /// The manifests that the reader read with no answer of the command of
    /// the language (05a); never in the map data.
    pub from_files: Vec<FromFiles>,
    /// The files that say which parts there are, and that the reader could
    /// not read: parts can be missing (29a, D985); never in the map data.
    pub unread: Vec<crate::Unread>,
}

/// The word of a known folder of an App of `hosts` (27b, D431), for
/// example `Rails views` for `app/views`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FolderWord {
    pub folder: String,
    pub word: String,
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
    /// What the part is on the path of a request (33a).
    pub stations: Vec<Station>,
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
            stations: Vec::new(),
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
}

impl Facts {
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

mod from_files;
mod order;

pub use from_files::FromFiles;

#[cfg(test)]
mod tests;
