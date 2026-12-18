//! The website that a Worker serves (19d, "The fact"; 06a): `main` and the
//! served folder of each scope, with the place of the key of the folder.
//! An environment with no `main` or no served folder takes the one of the
//! top level, as Wrangler does.

use ikarita_jsonc::{Member, Node, Value};
use ikarita_model::{Place, ReaderError, ServedFact};

/// The keys of the served folder, in the order of the reader.
const FOLDER_KEYS: [(&str, Option<&str>); 3] = [
    ("assets", Some("directory")),
    ("pages_build_output_dir", None),
    ("site", Some("bucket")),
];

/// One value of a scope: the text as written and the line of its key.
type Found = Option<(String, u32)>;

/// The facts `served-folder` of the Wrangler file at `path`.
///
/// # Errors
///
/// `BrokenManifest` when one of these keys has a value of the wrong type
/// (D134).
pub(crate) fn served(path: &str, top: &Node) -> Result<Vec<ServedFact>, ReaderError> {
    let (top_main, top_folder) = scope(path, top, "")?;
    let mut pairs = vec![(top_main.clone(), top_folder.clone())];
    if let Some(members) = top.member("env").and_then(|env| env.node.members()) {
        for environment in members {
            let prefix = format!("env.{}.", environment.key);
            let (main, folder) = scope(path, &environment.node, &prefix)?;
            pairs.push((
                main.or_else(|| top_main.clone()),
                folder.or_else(|| top_folder.clone()),
            ));
        }
    }
    let base = path.rsplit_once('/').map_or(".", |(folder, _)| folder);
    let mut facts: Vec<ServedFact> = pairs
        .into_iter()
        .filter_map(|(main, folder)| {
            let (main, _) = main?;
            let (folder, line) = folder?;
            Some(ServedFact {
                from_path: join(base, &main)?,
                to_path: join(base, &folder)?,
                place: Place::line(path, line),
                name: folder,
            })
        })
        .collect();
    facts.sort();
    facts.dedup();
    Ok(facts)
}

/// The `main` of each scope, from the root: the top level (`None`) first,
/// then each environment as the file writes it, with the `main` of the
/// top level when it has none (21c, "The relations of a job").
///
/// # Errors
///
/// `BrokenManifest` for a key of a scope with a value of the wrong type.
pub(crate) fn mains(path: &str, top: &Node) -> Result<Vec<(Option<String>, String)>, ReaderError> {
    let base = path.rsplit_once('/').map_or(".", |(folder, _)| folder);
    let (top_main, _) = scope(path, top, "")?;
    let mut mains = vec![(None, top_main.clone())];
    if let Some(members) = top.member("env").and_then(|env| env.node.members()) {
        for environment in members {
            let prefix = format!("env.{}.", environment.key);
            let (main, _) = scope(path, &environment.node, &prefix)?;
            mains.push((
                Some(environment.key.clone()),
                main.or_else(|| top_main.clone()),
            ));
        }
    }
    Ok(mains
        .into_iter()
        .filter_map(|(scope, main)| Some((scope, join(base, &main?.0)?)))
        .collect())
}

/// `main` and the served folder of one scope.
fn scope(path: &str, table: &Node, prefix: &str) -> Result<(Found, Found), ReaderError> {
    let main = table
        .member("main")
        .map(|member| text(path, member, &format!("{prefix}main")))
        .transpose()?;
    let mut folder = None;
    for (key, inner) in FOLDER_KEYS {
        let Some(member) = table.member(key) else {
            continue;
        };
        let found = match inner {
            None => Some(text(path, member, &format!("{prefix}{key}"))?),
            Some(inner) => {
                if member.node.members().is_none() {
                    return Err(broken(
                        path,
                        member.line,
                        format!("{prefix}{key} must be a table"),
                    ));
                }
                member
                    .node
                    .member(inner)
                    .map(|value| text(path, value, &format!("{prefix}{key}.{inner}")))
                    .transpose()?
            }
        };
        if folder.is_none() {
            folder = found;
        }
    }
    Ok((main, folder))
}

/// A text with the line of its key.
fn text(path: &str, member: &Member, key: &str) -> Result<(String, u32), ReaderError> {
    match &member.node.value {
        Value::Text(text) if !text.is_empty() => Ok((text.clone(), member.line)),
        Value::Text(_) => Err(broken(
            path,
            member.line,
            format!("{key} must not be empty"),
        )),
        _ => Err(broken(path, member.line, format!("{key} must be a string"))),
    }
}

fn broken(path: &str, line: u32, message: String) -> ReaderError {
    ReaderError::BrokenManifest {
        path: path.to_owned(),
        line: Some(line),
        message,
    }
}

/// The path of `relative` from `folder`, with each `.` and `..` removed;
/// `None` when it leaves the repository.
fn join(folder: &str, relative: &str) -> Option<String> {
    let mut names: Vec<&str> = if folder == "." {
        Vec::new()
    } else {
        folder.split('/').collect()
    };
    for name in relative.split('/') {
        match name {
            "" | "." => {}
            ".." => {
                names.pop()?;
            }
            _ => names.push(name),
        }
    }
    Some(if names.is_empty() {
        ".".to_owned()
    } else {
        names.join("/")
    })
}

#[cfg(test)]
mod tests {
    use super::served;

    #[test]
    fn each_scope_takes_the_main_and_the_folder_of_the_top_level() {
        let text = "{\n  \"main\": \"crates/shop-worker/build/index.js\",\n  \"assets\": {\n    \"directory\": \"web/dist\"\n  },\n  \"env\": { \"a\": { \"main\": \"src/a.ts\" }, \"b\": {} }\n}\n";
        let top = ikarita_jsonc::parse(text).expect("valid");
        let facts = served("wrangler.jsonc", &top).expect("facts");
        let pairs: Vec<(&str, &str, Option<u32>, &str)> = facts
            .iter()
            .map(|f| {
                (
                    f.from_path.as_str(),
                    f.to_path.as_str(),
                    f.place.line,
                    f.name.as_str(),
                )
            })
            .collect();
        assert_eq!(
            pairs,
            [
                (
                    "crates/shop-worker/build/index.js",
                    "web/dist",
                    Some(4),
                    "web/dist"
                ),
                ("src/a.ts", "web/dist", Some(4), "web/dist")
            ]
        );
    }

    #[test]
    fn no_main_no_fact_and_a_wrong_type_stops() {
        let top =
            ikarita_jsonc::parse(r#"{ "assets": { "directory": "./dist" } }"#).expect("valid");
        assert!(
            served("page/wrangler.jsonc", &top)
                .expect("facts")
                .is_empty()
        );
        let top = ikarita_jsonc::parse(r#"{ "main": "a.ts", "assets": { "directory": 1 } }"#)
            .expect("valid");
        assert!(served("wrangler.jsonc", &top).is_err());
        let top = ikarita_jsonc::parse(r#"{ "main": "a.ts", "site": { "bucket": "../../x" } }"#)
            .expect("valid");
        assert!(served("w/wrangler.jsonc", &top).expect("facts").is_empty());
    }
}
