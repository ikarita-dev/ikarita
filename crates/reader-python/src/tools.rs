use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{NotLookedFor, Place};

use crate::entries::{MCP_OTHER, TOOL_NOT_FIXED, entry};
use crate::look::{Look, Object};
use crate::parse::{Act, Call, Expr, HOLE};

/// The most servers inside one another, and the most starts of one server.
const DEPTH: usize = 6;
const STARTS: usize = 8;

pub(crate) const TOOL: &str = "python-mcp-tool";

/// The tools of the MCP servers of a run, each with the line of its code,
/// and the entries of what the map leaves out.
#[derive(Default)]
pub(crate) struct Tools {
    pub list: Vec<(String, Place)>,
    pub entries: Vec<NotLookedFor>,
}

/// True for a call that makes an MCP server: `MCPServer` of the package
/// `mcp`, or `FastMCP` of `fastmcp` and of `mcp` before version 2.
fn is_server(look: &Look<'_>, path: &str, call: &Call) -> bool {
    let of = |name: &str| {
        let last = name.rsplit('.').next();
        matches!(last, Some("FastMCP" | "MCPServer"))
    };
    call.last().starts_with(|c: char| c.is_ascii_uppercase())
        && (of(&call.name) || look.roots(path, &call.name).iter().any(|root| of(root)))
}

/// One tool: its name, and the line of its function.
fn tool(look: &Look<'_>, path: &str, act: &Act) -> Option<(String, Place)> {
    let call = &act.call;
    let given = call.of(&["name"]);
    let text = |value: &Expr| look.text(path, value, call.line);
    if let Some((function, line)) = &act.def {
        let name = given.or_else(|| call.args.first());
        let name = name.map_or_else(|| function.clone(), text);
        return Some((name, Place::line(path, *line)));
    }
    let Some(Expr::Name(function)) = call.args.first() else {
        return None;
    };
    let last = function.rsplit('.').next().unwrap_or(function);
    let name = given.map_or_else(|| last.to_owned(), text);
    let place = look.code(path, function);
    Some((name, place.unwrap_or_else(|| Place::line(path, call.line))))
}

/// The servers that a server takes in, each with the start that it gives
/// their names: `main.mount(jira, namespace="jira")` makes `jira_find` of
/// `find`.
type Mounts = BTreeMap<Object, Vec<(Object, String)>>;

fn mounts(look: &Look<'_>, kept: &[&str]) -> Mounts {
    let is = |path: &str, call: &Call| is_server(look, path, call);
    let mut found = Mounts::new();
    for path in kept {
        let acts = look.file(path).map_or(&[][..], |file| &file.web.acts);
        for Act { call, .. } in acts {
            if !matches!(call.last(), "mount" | "import_server") {
                continue;
            }
            let object = Expr::Name(call.object().to_owned());
            let parents = look.objects(path, &object, call.line, &is);
            let Some(child) = call.at(0, &["server"]).filter(|_| !parents.is_empty()) else {
                continue;
            };
            let start = call.at(1, &["namespace", "prefix"]);
            let start = start.map_or_else(String::new, |start| {
                format!("{}_", look.text(path, start, call.line))
            });
            for child in look.objects(path, child, call.line, &is) {
                let list = found.entry(child).or_default();
                list.extend(parents.iter().map(|parent| (parent.clone(), start.clone())));
            }
        }
    }
    found
}

/// Each start of the names of the tools of a server.
fn starts(mounts: &Mounts, server: &Object, left: usize) -> Vec<String> {
    let (Some(list), Some(left)) = (mounts.get(server), left.checked_sub(1)) else {
        return vec![String::new()];
    };
    let mut found = Vec::new();
    for (parent, start) in list {
        for before in starts(mounts, parent, left) {
            let whole = format!("{before}{start}");
            if found.len() < STARTS && !found.contains(&whole) {
                found.push(whole);
            }
        }
    }
    found
}

/// The tools of the kept files of each App (32f, D634).
pub(crate) fn tools(look: &Look<'_>, kept: &[&str]) -> Tools {
    let is = |path: &str, call: &Call| is_server(look, path, call);
    let mounts = mounts(look, kept);
    let mut found = Tools::default();
    let mut other: BTreeMap<usize, Place> = BTreeMap::new();
    let mut servers: BTreeSet<usize> = BTreeSet::new();
    for path in kept {
        let sets = look.file(path).map_or(&[][..], |file| &file.web.sets);
        let made = |value: &Expr| matches!(value, Expr::Call(call) if is(path, call));
        if sets.iter().any(|set| made(&set.value)) {
            servers.insert(look.app(path));
        }
    }
    for path in kept {
        let app = look.app(path);
        if !servers.contains(&app) {
            continue;
        }
        let acts = look.file(path).map_or(&[][..], |file| &file.web.acts);
        for act in acts {
            let call = &act.call;
            let last = call.last();
            if !matches!(last, "tool" | "add_tool" | "resource" | "prompt") {
                continue;
            }
            let object = Expr::Name(call.object().to_owned());
            // `def register(mcp):` says no type.
            let objects = look.objects(path, &object, call.line, &is);
            if call.object() != "mcp" && objects.is_empty() {
                continue;
            }
            if !last.ends_with("tool") {
                let place = Place::line(path, call.line);
                other.entry(app).or_insert(place);
                continue;
            }
            if let Some((name, place)) = tool(look, path, act) {
                if name.contains(HOLE) {
                    let entry = entry(TOOL_NOT_FIXED, Some(place.clone()));
                    found.entries.push(entry);
                }
                let starts = match objects.first() {
                    Some(server) => starts(&mounts, server, DEPTH),
                    None => vec![String::new()],
                };
                for start in starts {
                    let label = format!("tool {start}{name}");
                    found.list.push((label, place.clone()));
                }
            }
        }
    }
    let other = other.into_values();
    found
        .entries
        .extend(other.map(|place| entry(MCP_OTHER, Some(place))));
    found
}

#[cfg(test)]
mod tests {
    use crate::routes::tests::items;

    #[test]
    fn a_server_in_a_server_gives_its_names_a_start() {
        let found = items(&[
            (
                "a.py",
                "from fastmcp import FastMCP\nfrom b import jira\nmain = FastMCP('m')\nmain.mount(jira, namespace='jira')\nmain.mount(main)\n@main.tool\ndef go(): pass\n",
            ),
            (
                "b.py",
                "from fastmcp import FastMCP\nclass Own(FastMCP[int]): pass\njira = Own('j')\nlow = FastMCP('l')\njira.mount(low, 'low')\n@jira.tool\ndef find(): pass\n@low.tool\ndef deep(): pass\n",
            ),
        ]);
        assert_eq!(
            found,
            [
                "tool go a.py:7",
                "tool jira_find b.py:7",
                "tool jira_low_deep b.py:9",
            ]
        );
    }

    #[test]
    fn the_tools_of_a_server() {
        let found = items(&[
            (
                "server.py",
                "from fastmcp import FastMCP\nfrom more import find, register, NAME\nmcp = FastMCP('x')\nregister(mcp)\n@mcp.tool\ndef add(a): pass\n@mcp.tool('take-away')\ndef sub(a): pass\n@mcp.tool(name=NAME)\ndef c(): pass\n@mcp.tool(name=other())\ndef d(): pass\nmcp.add_tool(find)\n@mcp.resource('x://y')\ndef y(): pass\n@mcp.prompt()\ndef z(): pass\n@agent.tool\ndef no(): pass\n",
            ),
            (
                "more.py",
                "from mcp.server import MCPServer\nfrom langchain.tools import tool\nNAME = 'fixed'\ndef find(): pass\ndef register(mcp):\n    @mcp.tool()\n    def inner(): pass\ndef typed(server: MCPServer):\n    @server.tool()\n    def last(): pass\n@tool\ndef no(): pass\n",
            ),
        ]);
        assert_eq!(
            found,
            [
                "tool find more.py:4",
                "tool inner more.py:7",
                "tool last more.py:10",
                "tool add server.py:6",
                "tool fixed server.py:10",
                "tool take-away server.py:8",
                "tool … server.py:12",
                "? resources and prompts of an MCP server server.py:14",
                "? tools with a name that is not a fixed text server.py:12",
            ]
        );
    }
}
