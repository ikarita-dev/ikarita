use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{NotLookedFor, Place};

use crate::entries::{MCP_OTHER, TOOL_NOT_FIXED, entry};
use crate::look::Look;
use crate::parse::{Act, Call, Expr, HOLE};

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

/// The tools of the kept files of each App (32f, D634).
pub(crate) fn tools(look: &Look<'_>, kept: &[&str]) -> Tools {
    let is = |path: &str, call: &Call| is_server(look, path, call);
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
            if call.object() != "mcp" && look.objects(path, &object, call.line, &is).is_empty() {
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
                found.list.push((format!("tool {name}"), place));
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
