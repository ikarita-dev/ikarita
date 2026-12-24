use std::collections::BTreeMap;

use crate::look::Look;
use crate::parse::{Act, Call, Expr, HOLE};
use crate::routes::web::{Kind, kind};

pub(super) const CLICK: &str = "click-command";
pub(super) const TYPER: &str = "typer-command";
pub(super) const FLASK: &str = "flask-command";

/// A command, a group or an app of commands: its file and its name there.
pub(super) type Key = (String, String);

/// One command or group.
#[derive(Clone, Debug)]
pub(super) struct Node {
    /// Its own name; empty for an app of Typer with no name.
    pub label: String,
    pub pattern: &'static str,
    pub line: u32,
    pub group: bool,
    /// An app of Typer with a callback: one command is no program alone.
    pub callback: bool,
}

/// What holds a command.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Holder {
    Node(Key),
    /// The program `flask`, with the names before the command.
    Flask(String),
}

/// The commands of an App, and what holds each one.
#[derive(Default)]
pub(super) struct Graph {
    pub nodes: BTreeMap<Key, Node>,
    /// Each command below a holder, with the name that the call gives it.
    pub below: BTreeMap<Holder, Vec<(Key, Option<String>)>>,
}

/// The name that a library gives a function with no name in the code.
fn default_name(function: &str, pattern: &str) -> String {
    let name = function.to_lowercase().replace('_', "-");
    if pattern == TYPER {
        return name;
    }
    match name.rsplit_once('-') {
        Some((start, "command" | "cmd" | "group" | "grp")) => start.to_owned(),
        _ => name,
    }
}

/// True for the decorator `@click.command` itself.
fn is_click(call: &Call) -> bool {
    matches!(
        call.object(),
        "click" | "rich_click" | "asyncclick" | "cloup"
    )
}

impl Graph {
    pub(super) fn new(look: &Look<'_>, kept: &[&str]) -> Self {
        let mut graph = Graph::default();
        let mut waiting: Vec<(&str, &Act)> = Vec::new();
        for path in kept {
            let Some(file) = look.file(path) else {
                continue;
            };
            for set in &file.web.sets {
                if let Expr::Call(call) = &set.value {
                    graph.made(look, path, &set.name, call, set.line);
                }
            }
            let adds = |act: &&Act| match act.call.last() {
                "command" | "group" | "callback" => act.def.is_some(),
                "add_command" | "add_typer" => act.def.is_none(),
                _ => false,
            };
            waiting.extend(file.web.acts.iter().filter(adds).map(|act| (*path, act)));
        }
        // The group of a command can come later: again, until no command
        // finds its group.
        while !waiting.is_empty() {
            let before = waiting.len();
            waiting.retain(|(path, act)| !graph.act(look, path, act));
            if waiting.len() == before {
                break;
            }
        }
        graph
    }

    /// An object that holds commands: `app = typer.Typer()`.
    fn made(&mut self, look: &Look<'_>, path: &str, name: &str, call: &Call, line: u32) {
        let (pattern, given) = match call.name.as_str() {
            "typer.Typer" => (TYPER, call.of(&["name"])),
            "click.Group" | "click.CommandCollection" => (CLICK, call.at(0, &["name"])),
            "flask.cli.AppGroup" => (FLASK, call.at(0, &["name"])),
            _ => return,
        };
        let label = given.map_or_else(String::new, |given| look.text(path, given, line));
        self.nodes.insert(
            (path.to_owned(), name.to_owned()),
            Node {
                label,
                pattern,
                line,
                group: true,
                callback: call.of(&["callback"]).is_some(),
            },
        );
    }

    /// The command or the group of a name.
    fn key(&self, look: &Look<'_>, path: &str, full: &str) -> Option<Key> {
        let own = (path.to_owned(), full.to_owned());
        if self.nodes.contains_key(&own) {
            return Some(own);
        }
        let spot = look.find(path, full)?;
        let key = (spot.path, spot.name?);
        self.nodes.contains_key(&key).then_some(key)
    }

    /// What holds the commands of an object: a group, or `app.cli`.
    fn holder(&self, look: &Look<'_>, path: &str, full: &str, line: u32) -> Option<Holder> {
        if let Some(key) = self.key(look, path, full) {
            return Some(Holder::Node(key));
        }
        let object = full.strip_suffix(".cli")?;
        let is = |path: &str, call: &Call| {
            matches!(kind(look, path, call), Some(Kind::Flask | Kind::Blueprint))
        };
        let name = Expr::Name(object.to_owned());
        let Some(made) = look.objects(path, &name, line, &is).into_iter().next() else {
            let app = matches!(object, "app" | "application" | "flask.current_app");
            return app.then(|| Holder::Flask(String::new()));
        };
        let call = look.maker(&made)?;
        if kind(look, &made.path, call) == Some(Kind::Flask) {
            return Some(Holder::Flask(String::new()));
        }
        // The commands of a blueprint have its name before them.
        let group = call.of(&["cli_group"]).or_else(|| call.at(0, &["name"]));
        Some(Holder::Flask(match group {
            Some(Expr::Name(none)) if none == "None" => String::new(),
            Some(value) => look.text(&made.path, value, made.line),
            None => HOLE.to_string(),
        }))
    }

    /// Takes one decorator or one call; false when its group is not known
    /// yet.
    fn act(&mut self, look: &Look<'_>, path: &str, act: &Act) -> bool {
        let call = &act.call;
        let text = |value: &Expr| look.text(path, value, call.line);
        let Some((function, line)) = &act.def else {
            let holder = self.holder(look, path, call.object(), call.line);
            let child = match call.args.first() {
                Some(Expr::Name(name)) => self.key(look, path, name),
                _ => None,
            };
            let (Some(holder), Some(child)) = (holder, child) else {
                return false;
            };
            let name = call.of(&["name"]).or_else(|| call.args.get(1)).map(text);
            self.below.entry(holder).or_default().push((child, name));
            return true;
        };
        let holder = if is_click(call) {
            None
        } else {
            match self.holder(look, path, call.object(), call.line) {
                Some(holder) => Some(holder),
                None => return false,
            }
        };
        let pattern = match &holder {
            Some(Holder::Node(key)) => self.nodes[key].pattern,
            Some(Holder::Flask(_)) => FLASK,
            None => CLICK,
        };
        if call.last() == "callback" {
            if let Some(Holder::Node(key)) = &holder
                && let Some(node) = self.nodes.get_mut(key)
            {
                node.callback = true;
            }
            return true;
        }
        let name = call.at(0, &["name"]).filter(|value| {
            // `@click.command(cls=…)` has no name.
            !matches!(value, Expr::Name(none) if none == "None")
        });
        let label = name.map_or_else(|| default_name(function, pattern), text);
        let key = (path.to_owned(), function.clone());
        self.nodes.entry(key.clone()).or_insert(Node {
            label: label.clone(),
            pattern,
            line: *line,
            group: call.last() == "group",
            callback: false,
        });
        if let Some(holder) = holder {
            // One function can be a command of two groups.
            let list = self.below.entry(holder).or_default();
            list.push((key, Some(label)));
        }
        true
    }
}
