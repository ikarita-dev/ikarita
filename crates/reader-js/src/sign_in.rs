//! The files that set up a sign-in library: they call its set-up function, or a function of a package of the repository that calls it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::Place;
use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::apps::Owner;
use crate::blocks::walk;
use crate::child::Read;
use crate::named::function;
use crate::parse::{JsFile, fixed_text, line_of, source_of, text};
use crate::resolve::Target;
use crate::run::Run;
use crate::scan::Repo;

/// The functions that set up the sign-in, by the module of their library.
const CALLS: [(&str, &[&str]); 9] = [
    ("better-auth", &["betterAuth"]),
    ("better-auth/minimal", &["betterAuth"]),
    ("next-auth", &["default", "NextAuth"]),
    ("@clerk/nextjs/server", &["clerkMiddleware"]),
    ("@workos-inc/authkit-nextjs", &["authkitMiddleware"]),
    ("@auth0/nextjs-auth0", &["initAuth0"]),
    ("@auth0/nextjs-auth0/server", &["Auth0Client"]),
    ("@auth/express", &["ExpressAuth"]),
    ("lucia", &["Lucia", "lucia"]),
];

/// The types of the options of such a function: the file that writes the
/// options sets up the sign-in, and the route only passes them on.
const OPTIONS: [(&str, &[&str]); 1] = [(
    "next-auth",
    &["NextAuthOptions", "NextAuthConfig", "AuthOptions"],
)];

/// One set-up of a sign-in library.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SetUp {
    pub line: u32,
    /// The function at the top of the file that does it when another file
    /// calls it; none for code that runs when the file loads.
    pub function: Option<String>,
}

/// The words of a call that can start a sign-in, a sign-up or the message of
/// one. A call that only asks who is there has none.
const STARTS: [&str; 9] = [
    "signIn",
    "signUp",
    "requestPasswordReset",
    "forgetPassword",
    "forgotPassword",
    "sendVerificationEmail",
    "sendVerificationOTP",
    "sendVerificationOtp",
    "sendMagicLink",
];

pub(crate) fn can_start(name: &str) -> bool {
    STARTS.iter().any(|own| name.starts_with(own))
}

fn has(list: &[(&str, &[&str])], module: &str, name: &str) -> bool {
    let mut own = list.iter().filter(|(own, _)| *own == module);
    own.any(|(_, names)| names.contains(&name))
}

/// The names of this file for the functions and for the types.
fn names(top: &[Node<'_>], source: &str, file: &JsFile) -> (BTreeSet<String>, BTreeSet<String>) {
    let calls = file.taken.iter();
    let calls = calls.filter(|own| has(&CALLS, &own.module, &own.name));
    let calls = calls.map(|own| own.local.clone()).collect();
    let mut types = BTreeSet::new();
    for node in top.iter().filter(|own| own.kind() == "import_statement") {
        let Some(module) = source_of(*node).and_then(|own| fixed_text(own, source)) else {
            continue;
        };
        if !OPTIONS.iter().any(|(own, _)| *own == module) {
            continue;
        }
        walk(*node, &mut |node| {
            let own = (node.kind() == "import_specifier")
                .then(|| node.child_by_field_name("name"))
                .flatten();
            if let Some(name) = own.filter(|own| has(&OPTIONS, &module, text(*own, source))) {
                let local = node.child_by_field_name("alias").unwrap_or(name);
                types.insert(text(local, source).to_owned());
            }
        });
    }
    (calls, types)
}

/// The set-ups of a file, from its statements at the top.
pub(crate) fn set_ups(top: &[Node<'_>], source: &str, file: &JsFile) -> Vec<SetUp> {
    let (calls, types) = names(top, source, file);
    let mut found = Vec::new();
    if calls.is_empty() && types.is_empty() {
        return found;
    }
    let is_type = |node: Node<'_>| {
        let name = match node.kind() {
            "type_annotation" => node.named_child(0),
            _ => Some(node),
        };
        name.is_some_and(|own| types.contains(text(own, source)))
    };
    for node in top.iter().filter(|own| own.kind() != "import_statement") {
        let mut lines = Vec::new();
        walk(*node, &mut |node| {
            let is_set_up = match node.kind() {
                "call_expression" | "new_expression" => {
                    let field = match node.kind() {
                        "new_expression" => "constructor",
                        _ => "function",
                    };
                    let name = node.child_by_field_name(field);
                    name.is_some_and(|own| calls.contains(text(own, source)))
                }
                // `const options: NextAuthOptions = { … }`.
                "variable_declarator" => {
                    let kind = node.child_by_field_name("type");
                    node.child_by_field_name("value").is_some() && kind.is_some_and(is_type)
                }
                "satisfies_expression" => node.named_child(1).is_some_and(is_type),
                _ => false,
            };
            if is_set_up {
                lines.push(line_of(node));
            }
        });
        let function = function(*node, source).map(str::to_owned);
        found.extend(lines.into_iter().map(|line| SetUp {
            line,
            function: function.clone(),
        }));
    }
    found
}

/// The lines of the set-ups of each file: first the ones of the library, then
/// the ones of a function of a package that sets it up.
pub(crate) type SetUps<'r> = BTreeMap<&'r str, Vec<u32>>;

pub(crate) fn all<'r>(repo: &Repo<'_>, run: &'r Run, kept: &'r BTreeSet<String>) -> SetUps<'r> {
    let files: BTreeMap<&str, &JsFile> = kept
        .iter()
        .filter_map(|path| match run.reads.get(path) {
            Some(Read::File { file, .. }) => Some((path.as_str(), &**file)),
            _ => None,
        })
        .collect();
    let owner = |path: &str| match run.apps.owner(repo, path) {
        Owner::App(at) => Some(at),
        _ => None,
    };
    let mut found = SetUps::new();
    // The functions of each package that set up the sign-in.
    let mut given: HashMap<(usize, &str), &str> = HashMap::new();
    for (path, file) in &files {
        let mut lines: Vec<u32> = file.signs_in.iter().map(|own| own.line).collect();
        if lines.is_empty() {
            continue;
        }
        lines.sort_unstable();
        found.insert(path, lines);
        for name in file
            .signs_in
            .iter()
            .filter_map(|own| own.function.as_deref())
        {
            if let Some(app) = owner(path) {
                given.insert((app, name), path);
            }
        }
    }
    if given.is_empty() {
        return found;
    }
    for (path, file) in &files {
        for taken in &file.taken {
            let at = file.imports.iter().position(|own| own.name == taken.module);
            let target = at.and_then(|at| run.resolved.get(*path)?.get(at));
            let app = match target {
                Some((Target::File(to), _)) => owner(to),
                Some((Target::App(at), _)) => Some(*at),
                _ => None,
            };
            let Some(app) = app.filter(|app| owner(path) != Some(*app)) else {
                continue;
            };
            if !given.contains_key(&(app, taken.name.as_str())) {
                continue;
            }
            let used = file.blocks.iter();
            let used = used.filter(|own| own.uses.contains(&taken.local));
            let used: Vec<u32> = used.map(|own| own.first).collect();
            if !used.is_empty() {
                found.entry(path).or_default().extend(used);
            }
        }
    }
    found
}

/// The files of the map that set up a sign-in library.
pub(crate) fn files(set_ups: &SetUps<'_>) -> Vec<Place> {
    let first = set_ups.iter();
    first
        .filter_map(|(path, lines)| Some(Place::line(path, *lines.first()?)))
        .collect()
}

pub(crate) mod adapter;
pub(crate) mod fit;

#[cfg(test)]
mod tests;
