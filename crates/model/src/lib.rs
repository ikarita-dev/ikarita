//! The map data, its JSON form, the stable names and the types of the
//! reader boundary.

#![forbid(unsafe_code)]

mod address;
mod boundary;
mod catalog;
mod check;
mod code_files;
mod comments;
mod data_file;
mod description;
mod folder_call;
mod folder_part;
mod json;
mod kind;
mod map;
mod name;
mod once;
mod package;
pub mod page_files;
mod parse;
mod parse_units;
mod path;
mod pattern;
pub mod repo_path;
mod request_path;
mod route;
mod runner;
pub mod sql;
mod stable_name;
mod stack;
mod table_use;
pub mod tokens;
mod unread;
mod values;

pub use address::{
    Address, AddressFact, HOST_NOT_FIXED, ListenFact, LocalCallFact, PathCallFact, RouteFact,
    VarAddressFact, address_of, is_reserved, local_port,
};
pub use boundary::{
    Facts, FolderWord, FromFiles, PartFact, PartSharedName, Reader, SharedName, Tree, UsesFact,
    UsesTarget,
};
pub use catalog::{Catalog, CatalogError, HostRow, PackageRow, Target, catalog};
pub use check::MapProblem;
pub use code_files::{
    CODE_LIMIT, CodeFiles, CodeParser, CodeRead, CodeServer, PARSE_STACK, ReadOf,
};
pub use comments::{COMMENTS_LIMIT, Comments, CommentsRequest, unix_bytes, unix_text};
pub use data_file::{DATA_LIMIT, DataFiles, TOO_LARGE, read_start};
pub use description::{Description, EntryText, Text, writer_words};
pub use folder_call::{
    FolderCall, FolderFacts, FolderUse, SERVED_NOT_FIXED, SERVED_NOT_HERE, SERVED_WITH_CODE,
    TWO_FOLDERS, folder_facts, is_browser_file, is_query_file, not_fixed, whole_folder,
};
pub use folder_part::{
    CONFIG_FOLDER, CONTENT_FOLDER, FOLDER_NOT_FIXED, NO_WAY_IN, ROUTE_FILE, ReadFact,
    STATIC_FOLDER, ServedFact, ShownFact, TEMPLATE_FOLDER,
};
pub use json::ReadError;
pub use kind::{Kind, PartKind};
pub use map::{
    EntryPoint, FORMAT, Fact, Found, LeftOut, Map, NotLookedFor, NotRead, Page, Part, Place,
    Relation, Span,
};
pub use name::NAME;
pub use once::Once;
pub use package::{PackageFact, RunsFact, VariableFact, WorkerMainFact};
pub use parse::{
    CHILD_WORK, Give, ParseChannel, ParseServer, ParseStop, ParseUnit, SECONDS_FOR_EACH_FILE,
    Served, time_limit,
};
pub use parse_units::ask_units;
pub use path::is_relative_path;
pub use pattern::{Budget, Gives, Listed, PatternFound, PatternItem, over_the_limit};
pub use request_path::{
    AskFact, GROUP, GapFact, GapKind, ImportUse, NotFollowed, RouteGap, RoutePass, RouteStart,
    StepFact, Stop, WayInFact, WayLimits,
};
pub use route::{HOLE, route_match};
pub use runner::{CommandRunner, ReaderError, RunError, RunOutput};
pub use stable_name::{CrateKey, Folder, NameError, Qualifier, StableName};
pub use stack::on_large_stack;
pub use table_use::{
    FunctionLines, FunctionsTo, ModelTable, OpenQuery, TableAccess, TableColumn, TableColumns,
    TableFact, TableMade, TableRelations, TableWords,
};
pub use unread::Unread;
pub use values::{
    Ecosystem, FactKind, FactName, Form, Interface, LeftOutReason, Output, Program, ReaderId, Role,
    SharedNameType, Station, StoreKind,
};

#[cfg(test)]
mod tests;
