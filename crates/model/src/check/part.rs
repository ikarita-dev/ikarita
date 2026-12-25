//! The rules of one part of the map data (02a, 02b, 02c): its tree, its
//! role, its description, its lists, its span and its files.

use std::collections::HashMap;

use super::{MapProblem, check_place, containers, strictly_sorted};
use crate::description::{Description, Text};
use crate::map::{Part, Span};
use crate::path::is_relative_path;
use crate::stable_name::StableName;
use crate::values::{FactName, Form, Role, Station};

pub(super) fn check_part(
    part: &Part,
    parts: &HashMap<&StableName, &Part>,
) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(!name.as_str().is_empty(), "a part has an empty name");
    ensure!(
        name.as_str().starts_with(&format!("{}:", part.kind)),
        "{name}: the stable name does not start with its kind {}",
        part.kind
    );
    ensure!(
        part.kind.is_valid(),
        "{name}: {:?} is not a machine value of a kind",
        part.kind.as_str()
    );
    ensure!(!part.word.is_empty(), "{name}: the word is empty");
    ensure!(
        part.role.is_code() || part.form == Form::Plain,
        "{name}: only a code part has the form {}",
        part.form
    );
    ensure!(!part.label.is_empty(), "{name}: the label is empty");
    match &part.parent {
        None => ensure!(
            part.role.is_level_one(),
            "{name}: a part with the role {} needs a parent",
            part.role
        ),
        Some(parent_name) => {
            let parent = parts.get(parent_name);
            ensure!(
                parent.is_some(),
                "{name}: the parent {parent_name} is not a part"
            );
            let can_contain = parent.is_some_and(|parent| parent.role.can_contain(part.role));
            ensure!(
                can_contain,
                "{name}: the parent {parent_name} cannot contain it"
            );
            let depth = containers(part, parts).count();
            ensure!(depth <= parts.len(), "{name}: the parents make a cycle");
        }
    }
    let code = part.role.is_code();
    ensure!(
        strictly_sorted(&part.outputs),
        "{name}: the outputs are not sorted"
    );
    ensure!(
        code || part.outputs.is_empty(),
        "{name}: only a code part has outputs"
    );
    if let Some(description) = &part.description {
        // A program inside an App of another reader keeps the description
        // of its manifest (D440).
        let program = part
            .parent
            .as_ref()
            .and_then(|parent| parts.get(parent))
            .is_some_and(|parent| parent.role == Role::App && part.kind.as_str().ends_with("-app"));
        check_description(part, description, program)?;
    }
    // A code part has only the facts of its Ruby code: a base class and
    // the module of a Rails app (D424, D426).
    // A static folder has the facts of its files (28a).
    let folder = part.is_folder_part();
    ensure!(
        !code
            || part.facts.iter().all(|fact| match fact.name {
                FactName::BaseClass | FactName::Module | FactName::RunsIn => !folder,
                FactName::Files | FactName::Folders | FactName::ServedAt => folder,
                FactName::Urls => part.stations.contains(&Station::WayIn),
                _ => false,
            }),
        "{name}: a code part has a fact other than base-class, module and runs-in, or than files, folders and served-at, or than urls"
    );
    ensure!(
        part.role.is_code() || part.stations.is_empty(),
        "{name}: only a code part is a station of a request"
    );
    ensure!(
        strictly_sorted(&part.stations),
        "{name}: the stations are not sorted"
    );
    ensure!(
        !folder || !has_code_text(part),
        "{name}: a folder part has a description in the code"
    );
    ensure!(
        strictly_sorted(&part.facts),
        "{name}: the facts are not sorted"
    );
    ensure!(
        code || part.tags.is_empty(),
        "{name}: only a code part has tags"
    );
    ensure!(
        strictly_sorted(&part.tags),
        "{name}: the tags are not sorted"
    );
    ensure!(
        part.tags.iter().all(|tag| !tag.is_empty()),
        "{name}: a tag is empty"
    );
    ensure!(
        strictly_sorted(&part.entry_points),
        "{name}: the entry points are not sorted"
    );
    for entry in &part.entry_points {
        check_place(&entry.place, name.as_str())?;
    }
    ensure!(
        strictly_sorted(&part.pages),
        "{name}: the pages are not sorted"
    );
    for page in &part.pages {
        check_place(&page.place, name.as_str())?;
    }
    check_code(part)?;
    ensure!(
        strictly_sorted(&part.files),
        "{name}: the files are not sorted"
    );
    ensure!(
        code || folder || part.files.is_empty(),
        "{name}: only a code part or a folder part has files"
    );
    for file in &part.files {
        ensure!(
            is_relative_path(file),
            "{name}: the file {file:?} is not a path of the repository"
        );
    }
    Ok(())
}

/// True when the part has a text that comes from the code: a doc comment
/// or the description of a manifest. Only its entry in the description
/// file can describe a part that is not code (29a).
fn has_code_text(part: &Part) -> bool {
    part.description.as_ref().is_some_and(|description| {
        description.doc_comment.is_some() || description.manifest_description.is_some()
    })
}

fn check_description(
    part: &Part,
    description: &Description,
    program: bool,
) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        part.role.is_code() || !has_code_text(part),
        "{name}: only a code part has a description in the code"
    );
    ensure!(
        !description.summary.is_empty(),
        "{name}: the summary is empty"
    );
    ensure!(
        description.description_file.is_some() || has_code_text(part),
        "{name}: a description has no text"
    );
    ensure!(
        part.role == Role::App || program || description.manifest_description.is_none(),
        "{name}: only an app or a program inside an app has a description in its manifest"
    );
    if let (Some(cargo), None) = (
        &description.manifest_description,
        &description.description_file,
    ) {
        ensure!(
            description.summary == cargo.text,
            "{name}: the summary is not the description in Cargo.toml"
        );
    }
    if let Some(entry) = &description.description_file {
        ensure!(
            !entry.text.is_empty(),
            "{name}: the text of the description file is empty"
        );
    }
    for text in [&description.doc_comment, &description.manifest_description]
        .into_iter()
        .flatten()
    {
        check_text(name, text)?;
    }
    Ok(())
}

fn check_text(name: &StableName, text: &Text) -> Result<(), MapProblem> {
    ensure!(
        !text.text.is_empty(),
        "{name}: a text of the description is empty"
    );
    check_place(&text.place, name.as_str())?;
    ensure!(
        text.last_line >= text.place.line.unwrap_or(1),
        "{name}: a text ends before its first line"
    );
    Ok(())
}

/// The link to the code and the span (02a): an app has no line; a part
/// inside an app has a line exactly when it is written inside a file, and
/// then its span is in the same file and contains that line; a data store
/// has a line, and a content folder has none.
fn check_code(part: &Part) -> Result<(), MapProblem> {
    let name = &part.name;
    let code = &part.code;
    check_place(code, name.as_str())?;
    let line_ok = match part.role {
        Role::App => code.line.is_none(),
        Role::Inside => code.line.is_some() == part.span.is_some(),
        // The code of a content folder is a file of it (28a).
        Role::Data => code.line.is_none() == part.is_folder_part(),
        Role::Outside | Role::Job => true,
    };
    ensure!(
        line_ok,
        "{name}: the line of code does not fit the role {}",
        part.role
    );
    if let Some(span) = &part.span {
        check_span(part, span)?;
    }
    Ok(())
}

fn check_span(part: &Part, span: &Span) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        part.role == Role::Inside,
        "{name}: only a part inside an app has a span"
    );
    ensure!(
        span.path == part.code.path,
        "{name}: the span is not in the file of code"
    );
    ensure!(
        span.first_line >= 1 && span.first_line <= span.last_line,
        "{name}: the lines of the span are not in order"
    );
    let line = part.code.line.unwrap_or(0);
    ensure!(
        span.first_line <= line && line <= span.last_line,
        "{name}: the span does not contain the line of code"
    );
    ensure!(
        part.files.is_empty(),
        "{name}: a part with a span has files"
    );
    Ok(())
}

#[cfg(test)]
mod tests;
