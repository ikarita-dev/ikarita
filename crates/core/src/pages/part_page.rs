//! The page of a part (09c, "The page of a part", D110, D113): the
//! header, the path, the heading and the facts, what it is used for (a
//! service, a web address or a data store), what it does, what is not
//! known from the code, the entry points and pages, Uses, Used by, the
//! addresses to check, Neighbours and Inside.

use ikarita_model::{FactName, LeftOut, Part, Role};

use super::levels::level_blocks;
use super::readme::{README, count};
use super::relations::{entry_points, neighbours, uses_and_used_by};
use super::text::{code_link, code_span, one_line, page_link, quote};
use super::to_check::to_check;
use super::used_for::used_for;
use super::words::{
    NO_DESCRIPTION, NOT_KNOWN_HOST, left_out_line, not_known, outputs, role_word, summary, title,
    title_span,
};
use super::{Blocks, Pages, header};

/// The bytes of the page of a part.
pub(crate) fn page(pages: &Pages, part: &Part) -> String {
    let path = pages.path(&part.name);
    let mut blocks = Blocks::new();
    blocks.push(header("Part", &title(part), &summary(part), None));
    blocks.push(trail(pages, part, &path));
    blocks.push(format!("# {}", title_span(part)));
    blocks.lines(&facts(part, &path));
    if matches!(part.role, Role::Outside | Role::Data) {
        used_for(pages, part, &path, &mut blocks);
    }
    blocks.push("## What it does");
    what_it_does(part, &path, &mut blocks);
    let left_out: Vec<&LeftOut> = pages
        .map
        .left_out
        .iter()
        .filter(|item| item.app == part.name)
        .collect();
    if let Some(line) = left_out_line(&left_out) {
        blocks.push(line);
    }
    // The files of a content folder are in the repository (28b, need 17).
    let mut not_known: Vec<&str> = if part.is_folder_part() {
        Vec::new()
    } else {
        not_known(part.role).to_vec()
    };
    if part.facts.iter().any(|fact| fact.name == FactName::Host) {
        not_known.push(NOT_KNOWN_HOST);
    }
    if !not_known.is_empty() {
        blocks.push("## Not known from the code");
        let lines: Vec<String> = not_known.iter().map(|line| format!("- {line}")).collect();
        blocks.lines(&lines);
    }
    if part.role.is_code() {
        blocks.push("## Entry points and pages");
        blocks.lines(&entry_points(pages, part, &path));
    }
    uses_and_used_by(pages, part, &path, &mut blocks);
    to_check(pages, part, &mut blocks);
    blocks.push("## Neighbours");
    blocks.push(neighbours(pages, part));
    if let Some(level) = pages.inside(&part.name) {
        blocks.push("## Inside");
        blocks.push(format!(
            "This part has {} inside, {} outside and {}.",
            count(level.facts.parts, "part", "parts"),
            count(level.facts.outside, "related part", "related parts"),
            count(level.facts.relations, "relation", "relations")
        ));
        level_blocks(pages, level, &path, &mut blocks);
    }
    blocks.finish()
}

/// The path (D41, D94): `Map`, each part that contains the part from
/// level 1 down, then the title of the part.
fn trail(pages: &Pages, part: &Part, path: &str) -> String {
    let mut above = Vec::new();
    let mut parent = part.parent.as_ref().and_then(|name| pages.part(name));
    while let Some(item) = parent {
        if above.len() > pages.map.parts.len() {
            break;
        }
        above.push(item);
        parent = item.parent.as_ref().and_then(|name| pages.part(name));
    }
    let mut pieces = vec![page_link("Map", path, README)];
    pieces.extend(above.iter().rev().map(|item| pages.part_link(path, item)));
    pieces.push(title_span(part));
    pieces.join(" › ")
}

/// The facts: kind, role, output, code and tags.
fn facts(part: &Part, path: &str) -> Vec<String> {
    let mut lines = vec![format!("- Kind: {}", part.word)];
    if let Some(role) = role_word(part.role) {
        lines.push(format!("- Role: {role}"));
    }
    let outputs = outputs(part);
    if !outputs.is_empty() {
        lines.push(format!("- Output: {outputs}"));
    }
    // The code of a folder part is its folder, not a file of it (28a).
    let code = if part.is_folder_part() {
        ikarita_model::Place::file(&format!("{}/", part.name.key()))
    } else {
        part.code.clone()
    };
    lines.push(format!("- Code: {}", code_link(path, &code)));
    if !part.tags.is_empty() {
        let tags: Vec<String> = part.tags.iter().map(|tag| code_span(tag)).collect();
        lines.push(format!("- Tags: {}", tags.join(", ")));
    }
    // A code part has facts only from the Ruby reader: its base class and
    // the module of a Rails app (D424, D426).
    if part.needs_description() {
        lines.extend(part.facts.iter().map(|fact| {
            format!(
                "- {}: {}",
                super::words::store_fact_word(fact.name),
                code_span(&fact.value)
            )
        }));
    }
    lines
}

/// The blocks of "What it does" (D43, D52, D117, D516): the text of the
/// description file with its quiet line, then the texts of the code.
fn what_it_does(part: &Part, path: &str, blocks: &mut Blocks) {
    let entry = part
        .description
        .as_ref()
        .and_then(|description| description.description_file.as_ref());
    let more = part.description.as_ref().is_some_and(|description| {
        description.doc_comment.is_some() || description.manifest_description.is_some()
    });
    if let Some(entry) = entry {
        if more {
            blocks.push("The description file:");
        }
        blocks.lines(&quote(&entry.text));
        if let Some(line) = entry.written() {
            blocks.push(one_line(&line));
        }
        if part.needs_description() && !more {
            return;
        }
    }
    if !part.needs_description() {
        let lines: Vec<String> = part
            .facts
            .iter()
            .map(|fact| {
                let value = match fact.name {
                    FactName::DefinedIn
                    | FactName::WranglerFile
                    | FactName::VercelFile
                    | FactName::ScheduleFile => {
                        code_link(path, &ikarita_model::Place::file(&fact.value))
                    }
                    _ => match fact.chooser() {
                        Some(place) => code_link(path, &place),
                        None => code_span(&fact.value),
                    },
                };
                format!("- {}: {value}", super::words::store_fact_word(fact.name))
            })
            .collect();
        if lines.is_empty() {
            blocks.push("None.");
        } else {
            blocks.lines(&lines);
        }
        return;
    }
    let description = part.description.as_ref();
    let manifest = description.and_then(|d| d.manifest_description.as_ref());
    let doc = description.and_then(|d| d.doc_comment.as_ref());
    if let Some(manifest) = manifest {
        // The name of the manifest, for example `Cargo.toml` or
        // `package.json` (D231).
        let file = manifest.place.path.rsplit('/').next().unwrap_or_default();
        blocks.push(format!(
            "The `description` in `{file}`: {}",
            one_line(&manifest.text)
        ));
        if let Some(doc) = doc {
            blocks.push("The doc comment:");
            blocks.lines(&quote(&doc.text));
        }
        return;
    }
    match doc {
        Some(doc) => {
            if entry.is_some() {
                blocks.push("The doc comment:");
            }
            blocks.lines(&quote(&doc.text));
        }
        None => blocks.push(NO_DESCRIPTION),
    }
}
