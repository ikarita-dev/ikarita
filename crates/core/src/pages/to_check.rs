//! "Addresses to check" of a page (09c, D791): the routes that use a file, so that an agent reads what to check before it changes the code.

use std::collections::BTreeSet;

use ikarita_model::{Part, Role, TEMPLATE_FOLDER};

use super::text::code_span;
use super::{Blocks, Pages};
use crate::reach::Reached;

/// The most addresses of one file: a longer list helps no agent, and it
/// changes with each new route.
const MOST: usize = 16;

/// The section, for a folder of templates and for a file of code. A file
/// whose only routes are its own entry points and pages has none: they are above.
pub(super) fn to_check(pages: &Pages, part: &Part, blocks: &mut Blocks) {
    let lines: Vec<String> = if is_templates(part) {
        let folder = format!("{}/", part.name.key());
        let files = pages.reach.files.range(folder.clone()..);
        files
            .take_while(|(path, _)| path.starts_with(&folder))
            .filter(|(path, _)| !in_a_part_inside(pages, part, path))
            .map(|(path, reached)| {
                let name = code_span(&path[folder.len()..]);
                format!("- {name}: {}", addresses(pages, reached))
            })
            .collect()
    } else if part.role == Role::Inside
        && !part.is_route_part()
        && part.name.key() == part.code.path
    {
        let reached = pages.reach.files.get(&part.code.path);
        // The page of another framework is the name of a template.
        let addresses_of_pages = part.pages.iter().map(|page| page.label.as_str());
        let addresses_of_pages = addresses_of_pages.filter(|label| label.starts_with('/'));
        let own: BTreeSet<&str> = part
            .entry_points
            .iter()
            .map(|entry| entry.label.as_str())
            .chain(addresses_of_pages)
            .collect();
        let labels = |numbers: &[u32]| -> BTreeSet<&str> {
            numbers.iter().filter_map(|at| pages.route(*at)).collect()
        };
        let reached = reached
            .filter(|reached| !reached.approximate.is_empty() || labels(&reached.sure) != own);
        reached
            .map(|reached| format!("- {}", addresses(pages, reached)))
            .into_iter()
            .collect()
    } else {
        return;
    };
    if !lines.is_empty() {
        blocks.push("## Addresses to check");
        blocks.lines(&lines);
    }
}

/// The same words in the README: what the section says, and one time what it
/// leaves out, so that no page changes with it.
pub(super) fn about(pages: &Pages, blocks: &mut Blocks) {
    if pages.reach.files.is_empty() {
        return;
    }
    let limits = pages.reach.not_followed.iter();
    let limits: BTreeSet<&str> = limits.map(|limit| limit.text.as_str()).collect();
    let mut words = vec![
        "A page with the section \"Addresses to check\" names the addresses that use its file: check them after a change of it.",
    ];
    words.extend(limits);
    blocks.push("## Addresses to check");
    blocks.push(words.join(" "));
}

fn is_templates(part: &Part) -> bool {
    part.kind.as_str() == TEMPLATE_FOLDER.value
}

fn in_a_part_inside(pages: &Pages, part: &Part, path: &str) -> bool {
    let inside = pages.children.get(&part.name).into_iter().flatten();
    inside.filter(|child| is_templates(child)).any(|child| {
        let rest = path.strip_prefix(child.name.key());
        rest.is_some_and(|rest| rest.starts_with('/'))
    })
}

fn addresses(pages: &Pages, reached: &Reached) -> String {
    let of = |numbers: &[u32]| -> BTreeSet<&str> {
        let labels = numbers.iter().filter_map(|at| pages.route(*at));
        // The label of a page is only its address.
        labels
            .map(|label| label.split_once(' ').map_or(label, |own| own.1))
            .collect()
    };
    let sure = of(&reached.sure);
    let other: BTreeSet<&str> = of(&reached.approximate)
        .difference(&sure)
        .copied()
        .collect();
    if sure.len() + other.len() > MOST {
        return format!("More than {MOST} routes");
    }
    let list = |all: &BTreeSet<&str>| {
        let all: Vec<String> = all.iter().map(|address| code_span(address)).collect();
        all.join(", ")
    };
    match (sure.is_empty(), other.is_empty()) {
        (_, true) => list(&sure),
        (true, false) => format!("approximate: {}", list(&other)),
        (false, false) => format!("{}, approximate: {}", list(&sure), list(&other)),
    }
}
