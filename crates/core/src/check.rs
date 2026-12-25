//! The check of the facts of each reader (03a, "The core checks the
//! facts"; 07a). A failure is a defect of the reader: the tool stops with
//! an internal error that names the reader.

use std::collections::{HashMap, HashSet};

use ikarita_model::{
    FactKind, Facts, PartFact, Place, ReaderId, Role, StableName, Tree, UsesFact, UsesTarget,
};

use crate::error::{CoreError, defect};
use crate::folder_parts::is_static;
use crate::run::ReaderFacts;

/// Checks the facts of each reader against the tree.
///
/// # Errors
///
/// `Internal` for the first defect, in reader order.
pub(crate) fn check_facts(tree: &Tree, all: &[ReaderFacts]) -> Result<(), CoreError> {
    let files: HashSet<&str> = tree.files.iter().map(String::as_str).collect();
    let mut givers: HashMap<&StableName, ReaderId> = HashMap::new();
    for ReaderFacts { reader, facts } in all {
        let reader = *reader;
        for part in &facts.parts {
            // Two readers can give one static folder; the core joins them
            // (28a).
            if let Some(first) = givers.insert(&part.name, reader)
                && (first == reader || !is_static(part))
            {
                let name = &part.name;
                let message = if first == reader {
                    format!("the stable name {name} two times")
                } else {
                    format!("the stable name {name}, which the reader {first} also gives")
                };
                return Err(defect(reader, message));
            }
        }
        let paths = Paths {
            reader,
            files: &files,
        };
        check_reader(reader, facts, &paths)?;
    }
    Ok(())
}

fn check_reader(reader: ReaderId, facts: &Facts, paths: &Paths) -> Result<(), CoreError> {
    let parts: HashMap<&StableName, &PartFact> =
        facts.parts.iter().map(|part| (&part.name, part)).collect();
    for part in &facts.parts {
        check_part(reader, part, &parts, paths)?;
    }
    for fact in &facts.uses {
        check_uses(reader, fact, &parts)?;
        paths.place(&fact.place, &|| format!("a use from {}", fact.from))?;
    }
    for path in &facts.not_owned {
        paths.file(path, &|| "notOwned".to_owned())?;
    }
    check_reader_facts(reader, facts, &parts, paths)?;
    for entry in &facts.not_looked_for {
        if let Some(place) = &entry.place {
            paths.place(place, &|| {
                format!("the entry {:?} of notLookedFor", entry.text)
            })?;
        }
    }
    Ok(())
}

fn check_part(
    reader: ReaderId,
    part: &PartFact,
    parts: &HashMap<&StableName, &PartFact>,
    paths: &Paths,
) -> Result<(), CoreError> {
    let name = &part.name;
    if let Some(parent) = &part.parent {
        match parts.get(parent) {
            None => {
                return Err(defect(
                    reader,
                    format!("the part {name} with the parent {parent}, which is not a part"),
                ));
            }
            Some(container) if !container.role.can_contain(part.role) => {
                return Err(defect(
                    reader,
                    format!(
                        "the part {name} with the parent {parent}, of the role {} that cannot contain the role {}",
                        container.role, part.role
                    ),
                ));
            }
            Some(_) => {}
        }
    }
    let inside_a_file = part.role == Role::Inside && part.code.line.is_some();
    if part.span.is_some() && !inside_a_file {
        return Err(defect(
            reader,
            format!("a span on the part {name}, which is not a part written inside a file"),
        ));
    }
    for shared in &part.shared_names {
        if part.role != Role::Data {
            return Err(defect(
                reader,
                format!("a shared name on the part {name}, which is not a data store"),
            ));
        }
        if shared.kind != part.kind {
            return Err(defect(
                reader,
                format!(
                    "a shared name of the kind {} on the part {name} of the kind {}",
                    shared.kind, part.kind
                ),
            ));
        }
        paths.place(&shared.place, &|| format!("a shared name of {name}"))?;
    }
    check_part_paths(part, paths)
}

fn check_part_paths(part: &PartFact, paths: &Paths) -> Result<(), CoreError> {
    let owner = || format!("the part {}", part.name);
    paths.place(&part.code, &owner)?;
    if let Some(span) = &part.span {
        paths.file(&span.path, &owner)?;
    }
    for path in &part.own_files {
        paths.file(path, &owner)?;
    }
    for text in [&part.doc_comment, &part.manifest_description]
        .into_iter()
        .flatten()
    {
        paths.place(&text.place, &owner)?;
    }
    for entry in &part.entry_points {
        paths.place(&entry.place, &owner)?;
    }
    for page in &part.pages {
        paths.place(&page.place, &owner)?;
    }
    Ok(())
}

/// The `from` of a package, a variable, an address or a path call is a
/// code part of the reader; the job of a `RunsFact` is a job of the
/// reader; each place is in the list (21a, 21c, 22a, 22c).
fn check_reader_facts(
    reader: ReaderId,
    facts: &Facts,
    parts: &HashMap<&StableName, &PartFact>,
    paths: &Paths,
) -> Result<(), CoreError> {
    let code = |from: &StableName, what: &str| match parts.get(from) {
        Some(part) if part.role.is_code() => Ok(()),
        _ => Err(defect(
            reader,
            format!("{what} of {from}, which is not a code part"),
        )),
    };
    for fact in &facts.packages {
        code(&fact.from, "a package")?;
        paths.place(&fact.place, &|| format!("a package of {}", fact.from))?;
    }
    for fact in &facts.variables {
        code(&fact.from, "a variable")?;
        paths.place(&fact.place, &|| format!("a variable of {}", fact.from))?;
    }
    for fact in &facts.addresses {
        code(&fact.from, "an address")?;
        paths.place(&fact.place, &|| format!("an address of {}", fact.from))?;
    }
    for fact in &facts.path_calls {
        code(&fact.from, "a path call")?;
        paths.place(&fact.place, &|| format!("a path call of {}", fact.from))?;
    }
    for fact in &facts.reads {
        code(&fact.from, "a read")?;
        paths.place(&fact.place, &|| format!("a read of {}", fact.from))?;
    }
    for place in facts
        .routes
        .iter()
        .map(|fact| &fact.place)
        .chain(facts.var_addresses.iter().map(|fact| &fact.place))
    {
        paths.place(place, &|| {
            "a route or a variable of a Wrangler file".to_owned()
        })?;
    }
    for fact in &facts.mains {
        paths.place(&fact.place, &|| format!("the main of {}", fact.file))?;
    }
    for app in facts.joins.iter().chain(&facts.hosts) {
        let folder = parts
            .get(app)
            .filter(|part| part.role == Role::App)
            .and_then(|part| part.folder.as_ref());
        if folder.is_none() {
            return Err(defect(
                reader,
                format!("a join of the App {app}, which is not an App with a folder"),
            ));
        }
    }
    for fact in &facts.runs {
        if !parts
            .get(&fact.job)
            .is_some_and(|job| job.role == Role::Job)
        {
            return Err(defect(
                reader,
                format!("a job {} that runs code, which is not a job", fact.job),
            ));
        }
        paths.place(&fact.place, &|| format!("the job {}", fact.job))?;
    }
    Ok(())
}

/// The `from` and `to` of a use are parts of the reader, and the fact is
/// `binding` exactly with `toName`.
fn check_uses(
    reader: ReaderId,
    fact: &UsesFact,
    parts: &HashMap<&StableName, &PartFact>,
) -> Result<(), CoreError> {
    let from = &fact.from;
    if !parts.contains_key(from) {
        return Err(defect(
            reader,
            format!("a use from {from}, which is not a part"),
        ));
    }
    if let UsesTarget::Part(to) = &fact.target
        && !parts.contains_key(to)
    {
        return Err(defect(
            reader,
            format!("a use from {from} to {to}, which is not a part"),
        ));
    }
    let shared = matches!(fact.target, UsesTarget::Shared(_));
    // The core gives `package`, the served folders and the folders that the
    // code reads itself (21a, 19d, 28a);
    // only `consumes` and `runs` (21c) `constant` (27c) and `class-name` (31c) of a reader
    // have a name.
    let core =
        matches!(fact.fact, FactKind::Package | FactKind::ReadsFolder) || fact.fact.is_served();
    let named = matches!(
        fact.fact,
        FactKind::Consumes | FactKind::Runs | FactKind::Constant | FactKind::ClassName
    ) || fact.fact.is_call()
        || fact.fact.is_of_request();
    let name = fact.name.as_ref().is_some_and(|name| !name.is_empty());
    if core || name != named || (!named && fact.name.is_some()) {
        return Err(defect(
            reader,
            format!(
                "a use from {from} with the fact {} and {}, which no reader can give",
                fact.fact,
                if fact.name.is_some() {
                    "a name"
                } else {
                    "no name"
                }
            ),
        ));
    }
    if shared == (fact.fact == FactKind::Binding) {
        Ok(())
    } else {
        let target = if shared { "toName" } else { "to" };
        Err(defect(
            reader,
            format!(
                "a use from {from} with the fact {} and {target}, which no reader can give",
                fact.fact
            ),
        ))
    }
}

/// The check that each path of the facts is in the list of files.
struct Paths<'a> {
    reader: ReaderId,
    files: &'a HashSet<&'a str>,
}

impl Paths<'_> {
    /// `owner` makes the text of the message only when the check fails.
    fn file(&self, path: &str, owner: &dyn Fn() -> String) -> Result<(), CoreError> {
        if self.files.contains(path) {
            Ok(())
        } else {
            Err(defect(
                self.reader,
                format!(
                    "the path {path} in {}, which is not in the list of files",
                    owner()
                ),
            ))
        }
    }

    fn place(&self, place: &Place, owner: &dyn Fn() -> String) -> Result<(), CoreError> {
        self.file(&place.path, owner)
    }
}

#[cfg(test)]
mod package_tests;
#[cfg(test)]
mod tests;
