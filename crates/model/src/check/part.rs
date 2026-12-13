//! The rules of one part of the map data (02a, 02b, 02c): its tree, its
//! outputs, its description, its lists, its span and its files.

use std::collections::HashMap;

use super::{MapProblem, check_place, containers, strictly_sorted};
use crate::map::{Description, Part, Span, Text};
use crate::path::is_relative_path;
use crate::stable_name::StableName;
use crate::values::{Kind, Output};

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
    ensure!(!part.label.is_empty(), "{name}: the label is empty");
    match &part.parent {
        None => ensure!(
            part.kind.is_level_one(),
            "{name}: a {} needs a parent",
            part.kind
        ),
        Some(parent_name) => {
            let parent = parts.get(parent_name);
            ensure!(
                parent.is_some(),
                "{name}: the parent {parent_name} is not a part"
            );
            let can_contain = parent.is_some_and(|parent| parent.kind.can_contain(part.kind));
            ensure!(
                can_contain,
                "{name}: the parent {parent_name} cannot contain it"
            );
            let depth = containers(part, parts).count();
            ensure!(depth <= parts.len(), "{name}: the parents make a cycle");
        }
    }
    check_outputs(part)?;
    if let Some(description) = &part.description {
        check_description(part, description)?;
    }
    let store = part.kind.is_data_store();
    ensure!(
        store || part.facts.is_empty(),
        "{name}: a code part has facts"
    );
    ensure!(
        strictly_sorted(&part.facts),
        "{name}: the facts are not sorted"
    );
    let tagged = matches!(part.kind, Kind::Crate | Kind::GoPackage);
    ensure!(
        tagged || part.tags.is_empty(),
        "{name}: a {} has tags",
        part.kind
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
        !store || part.files.is_empty(),
        "{name}: a data store has files"
    );
    for file in &part.files {
        ensure!(
            is_relative_path(file),
            "{name}: the file {file:?} is not a path of the repository"
        );
    }
    Ok(())
}

fn check_outputs(part: &Part) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        strictly_sorted(&part.outputs),
        "{name}: the outputs are not sorted"
    );
    let outputs = part.outputs.as_slice();
    let valid = match part.kind {
        Kind::Crate => !outputs.is_empty(),
        Kind::GoPackage => matches!(outputs, [Output::Library] | [Output::Binary]),
        _ => outputs.is_empty(),
    };
    ensure!(valid, "{name}: a {} cannot have these outputs", part.kind);
    Ok(())
}

fn check_description(part: &Part, description: &Description) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        !part.kind.is_data_store(),
        "{name}: a data store has a description"
    );
    ensure!(
        !description.summary.is_empty(),
        "{name}: the summary is empty"
    );
    ensure!(
        description.doc_comment.is_some() || description.cargo_description.is_some(),
        "{name}: a description has no text"
    );
    ensure!(
        part.kind == Kind::Crate || description.cargo_description.is_none(),
        "{name}: only a crate has a description in Cargo.toml"
    );
    if let Some(cargo) = &description.cargo_description {
        ensure!(
            description.summary == cargo.text,
            "{name}: the summary is not the description in Cargo.toml"
        );
    }
    for text in [&description.doc_comment, &description.cargo_description]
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

/// The link to the code and the span (02a): a data store has a line; a
/// crate, a Go module and a Go package have none; a module has a line
/// exactly when it is written inside a file, and then its span is in the
/// same file and contains that line.
fn check_code(part: &Part) -> Result<(), MapProblem> {
    let name = &part.name;
    let code = &part.code;
    check_place(code, name.as_str())?;
    let line_ok = match part.kind {
        Kind::Crate | Kind::GoModule | Kind::GoPackage => code.line.is_none(),
        Kind::Module => code.line.is_some() == part.span.is_some(),
        Kind::D1 | Kind::R2 | Kind::Kv | Kind::Queue | Kind::DurableObject => code.line.is_some(),
    };
    ensure!(
        line_ok,
        "{name}: the line of code does not fit a {}",
        part.kind
    );
    if let Some(span) = &part.span {
        check_span(part, span)?;
    }
    Ok(())
}

fn check_span(part: &Part, span: &Span) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        part.kind == Kind::Module,
        "{name}: only a module has a span"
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
        "{name}: a module with a span has files"
    );
    Ok(())
}

#[cfg(test)]
mod tests;
