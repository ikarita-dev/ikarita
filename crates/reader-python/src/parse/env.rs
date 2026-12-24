use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::names::Names;
use super::{arguments, fixed_text, line_of};

/// One read of an environment variable (32d, D627); no name for one that is
/// not a fixed text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EnvRead {
    pub name: Option<String>,
    pub line: u32,
}

/// The methods of `environ.Env` that read a variable.
const METHODS: [&str; 16] = [
    "str",
    "bool",
    "int",
    "float",
    "json",
    "list",
    "tuple",
    "dict",
    "url",
    "path",
    "db",
    "db_url",
    "cache",
    "cache_url",
    "email",
    "bytes",
];

/// The read that a node makes: `os.environ["X"]`, `os.getenv("X")`,
/// `env("X")`, `config("X")`.
pub(super) fn read(node: Node<'_>, source: &str, names: &Names) -> Option<EnvRead> {
    let given = |argument: Option<Node<'_>>| {
        let name = argument.and_then(|node| fixed_text(node, source));
        Some(EnvRead {
            name: name.filter(|name| is_name(name)),
            line: line_of(node),
        })
    };
    match node.kind() {
        "subscript" => {
            let full = names.full(node.child_by_field_name("value")?, source)?;
            (full == "os.environ").then(|| given(node.child_by_field_name("subscript")))?
        }
        "call" => {
            let full = names.full(node.child_by_field_name("function")?, source)?;
            let argument = || arguments(node, source).plain.first().copied();
            if matches!(
                full.as_str(),
                "os.getenv" | "os.environ.get" | "os.environ.pop"
            ) {
                return given(argument());
            }
            // These objects have no fixed name, so only a fixed name of a
            // variable counts.
            let object = match full.rsplit_once('.') {
                Some((object, method)) if METHODS.contains(&method) => object,
                _ => full.as_str(),
            };
            let sure = matches!(object, "env" | "decouple.config" | "decouple.AutoConfig")
                || object.ends_with(".env") && !object.starts_with("os.");
            if !sure && object != "config" {
                return None;
            }
            let argument = argument();
            let reader = sure || names.full(argument?, source).is_none();
            let found = given(argument)?;
            (reader && found.name.is_some()).then_some(found)
        }
        _ => None,
    }
}

/// The form of the name of a variable.
pub(super) fn is_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
