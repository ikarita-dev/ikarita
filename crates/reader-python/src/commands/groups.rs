use std::collections::BTreeSet;

use ikarita_model::{Budget, Place};

use super::graph::{FLASK, Graph, Holder, Key, TYPER};
use super::{Commands, Programs};
use crate::look::Look;
use crate::parse::HOLE;

/// The most groups inside one another.
const DEPTH: usize = 16;

struct Walk<'g> {
    graph: &'g Graph,
    found: &'g mut Commands,
    budget: Budget,
}

fn join(start: &str, name: &str) -> String {
    match (start.is_empty(), name.is_empty()) {
        (true, _) => name.to_owned(),
        (_, true) => start.to_owned(),
        _ => format!("{start} {name}"),
    }
}

impl Walk<'_> {
    /// The commands at and below one node; `label` is what a person types
    /// for it.
    fn node(&mut self, key: &Key, label: &str, left: usize) {
        let graph = self.graph;
        let (Some(node), Some(left)) = (graph.nodes.get(key), left.checked_sub(1)) else {
            return;
        };
        let below = graph.below.get(&Holder::Node(key.clone()));
        let below = below.map_or(&[][..], Vec::as_slice);
        if below.is_empty() {
            if self.budget.item(label.len()) {
                let place = Place::line(&key.0, node.line);
                self.found.add(label.to_owned(), node.pattern, place);
            }
            return;
        }
        // Typer runs an app with one command and nothing else directly.
        let alone = node.pattern == TYPER
            && !node.callback
            && matches!(below, [(one, _)] if graph.nodes.get(one).is_some_and(|n| !n.group));
        for (child, name) in below {
            let own = graph.nodes.get(child).map_or("", |child| &child.label);
            let name = if alone && left + 1 == DEPTH {
                ""
            } else {
                name.as_deref().unwrap_or(own)
            };
            if !self.budget.steps(1) {
                return;
            }
            self.node(child, &join(label, name), left);
        }
    }
}

/// The commands of Click, Typer and Flask of one App.
pub(super) fn commands(
    look: &Look<'_>,
    app: &str,
    kept: &[&str],
    programs: &Programs,
    found: &mut Commands,
) {
    let graph = Graph::new(look, kept);
    let inside: BTreeSet<&Key> = graph.below.values().flatten().map(|(key, _)| key).collect();
    let mut walk = Walk {
        graph: &graph,
        found,
        budget: Budget::default(),
    };
    for (holder, below) in &graph.below {
        let Holder::Flask(group) = holder else {
            continue;
        };
        for (key, name) in below {
            let own = graph.nodes.get(key).map_or("", |node| &node.label);
            let start = join("flask", group);
            let label = join(&start, name.as_deref().unwrap_or(own));
            walk.node(key, &label, DEPTH - 1);
        }
    }
    for (key, node) in &graph.nodes {
        let place = Place::line(&key.0, node.line);
        walk.found.check(&node.label, place);
        // An app or a group with no command says nothing.
        let empty = node.group && !graph.below.contains_key(&Holder::Node(key.clone()));
        if inside.contains(key) || empty {
            continue;
        }
        let starts = programs.of(&key.0, &key.1);
        for start in &starts {
            walk.node(key, start, DEPTH);
        }
        if starts.is_empty() {
            // No file says how a person starts it.
            let start = if node.pattern == FLASK { "flask" } else { "" };
            let hole = HOLE.to_string();
            let start = join(if start.is_empty() { &hole } else { start }, &node.label);
            walk.found.check(&start, Place::line(&key.0, node.line));
            walk.node(key, &start, DEPTH);
        }
    }
    let entry = walk.budget.entry("click-command", Place::file(app));
    found.entries.extend(entry);
}
