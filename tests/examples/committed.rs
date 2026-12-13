//! `expected/docs/<name>/` of each example (03b, 09e "Tests"): the set of
//! the map files and the bytes of each, made two times, and the checks of
//! 09e on each file: the byte rules, the header, the links and the paths.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

use yaml_rust2::{Yaml, YamlLoader};

use ikarita_core::{CoreMap, MapFile, map_files, map_folder, page_paths, part_summary};
use ikarita_model::{Map, NAME};

use super::harness::{Run, Update, difference, snapshot, write};

/// The version of the tool that the tests give to the core (09e).
pub const VERSION: &str = "0.0.0";

/// Compares (or writes) `expected/docs/<name>/`, after the checks of 09e.
///
/// # Errors
///
/// A text that names the first file that is different or the first rule
/// that a file breaks.
pub fn check_committed(example: &Path, made: &CoreMap, run: &Run) -> Result<(), String> {
    let files = map_files(&made.map, VERSION);
    if map_files(&made.map, VERSION) != files {
        return Err("a second run of the pages gave different bytes".to_owned());
    }
    let problems = problems(&made.map, &files, &example.join("repo"));
    if !problems.is_empty() {
        return Err(format!(
            "the committed map breaks a rule of 09e:\n{}",
            problems.join("\n")
        ));
    }
    let folder = example.join("expected").join(map_folder());
    if !folder.exists() && run.update != Update::New {
        return Ok(());
    }
    let expected = if folder.exists() {
        snapshot(&folder)
            .map_err(|error| format!("{} cannot be read: {error}", folder.display()))?
    } else {
        BTreeMap::new()
    };
    let made: BTreeMap<String, Vec<u8>> = files
        .into_iter()
        .map(|file| (file.path, file.bytes))
        .collect();
    if expected == made {
        return Ok(());
    }
    if run.update != Update::No {
        if folder.exists() {
            fs::remove_dir_all(&folder).map_err(|error| error.to_string())?;
        }
        for (path, bytes) in &made {
            let text = String::from_utf8_lossy(bytes);
            write(&folder.join(path), &text)?;
        }
        return Ok(());
    }
    Err(first_difference(&expected, &made))
}

/// The first file that is missing, extra or different.
fn first_difference(
    expected: &BTreeMap<String, Vec<u8>>,
    made: &BTreeMap<String, Vec<u8>>,
) -> String {
    let folder = map_folder();
    for (path, bytes) in made {
        match expected.get(path) {
            None => return format!("expected/{folder}/{path} does not exist"),
            Some(old) if old != bytes => {
                return format!(
                    "expected/{folder}/{path} is different:\n{}",
                    difference(
                        &String::from_utf8_lossy(old),
                        &String::from_utf8_lossy(bytes)
                    )
                );
            }
            Some(_) => {}
        }
    }
    let extra: Vec<&String> = expected
        .keys()
        .filter(|path| !made.contains_key(*path))
        .collect();
    format!("expected/{folder}/ has files that the run did not make: {extra:?}")
}

/// Each rule of 09e, "Tests", that the files break.
pub fn problems(map: &Map, files: &[MapFile], repo: &Path) -> Vec<String> {
    let mut found = Vec::new();
    found.extend(not_looked_for_texts(map));
    let paths: HashSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let summaries: HashMap<String, String> = page_paths(map)
        .into_iter()
        .filter_map(|(name, path)| {
            let part = map.parts.iter().find(|part| part.name == name)?;
            Some((path, part_summary(part)))
        })
        .collect();
    let mut lower = HashSet::new();
    for file in files {
        let fail = |text: String| format!("{}: {text}", file.path);
        let Ok(text) = std::str::from_utf8(&file.bytes) else {
            found.push(fail("not UTF-8".to_owned()));
            continue;
        };
        found.extend(byte_rules(text).into_iter().map(fail));
        if !file.path.ends_with(".md") {
            continue;
        }
        // 4. The characters of a path, and no two equal in lower case.
        let allowed =
            |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-.~+@/".contains(c);
        if file.path != "README.md" && !file.path.chars().all(allowed) {
            found.push(fail(
                "the path has a character outside the path rule".to_owned(),
            ));
        }
        if !lower.insert(file.path.to_lowercase()) {
            found.push(fail("two paths are equal in lower case".to_owned()));
        }
        // 2. The header.
        let summary = summaries.get(&file.path).map(String::as_str);
        if let Err(problem) = header(text, file.path == "README.md", summary) {
            found.push(fail(problem));
        }
        // 3. The links.
        found.extend(links(text, &file.path, &paths, repo).into_iter().map(fail));
    }
    found
}

/// The byte rules of 09b: no byte order mark, LF only, one LF at the end,
/// no tab, no space at the end of a line, no two empty lines together,
/// no empty line at the start.
fn byte_rules(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rule = |broken: bool, what: &str| {
        if broken {
            found.push(what.to_owned());
        }
    };
    rule(text.starts_with('\u{feff}'), "a byte order mark");
    rule(text.contains('\r'), "a CR");
    rule(
        !text.ends_with('\n') || text.ends_with("\n\n"),
        "not exactly one LF at the end",
    );
    rule(text.contains('\t'), "a tab");
    rule(text.contains(" \n"), "a space at the end of a line");
    rule(text.contains("\n\n\n"), "two empty lines together");
    rule(text.starts_with('\n'), "an empty line at the start");
    found
}

/// Check 2: the header parses as YAML, has the keys of its type in order,
/// and its `description` is the summary of the part.
fn header(text: &str, readme: bool, summary: Option<&str>) -> Result<(), String> {
    let body = text.strip_prefix("---\n").ok_or("no header")?;
    let end = body.find("\n---\n").ok_or("the header does not end")?;
    let docs = YamlLoader::load_from_str(&body[..end]).map_err(|error| error.to_string())?;
    let Some(Yaml::Hash(hash)) = docs.first() else {
        return Err("the header is not a YAML mapping".to_owned());
    };
    let keys: Vec<&str> = hash.keys().filter_map(Yaml::as_str).collect();
    let format = format!("x-{NAME}-format");
    let version = format!("x-{NAME}-version");
    let mut wanted = vec!["type", "title", "description", format.as_str()];
    if readme {
        wanted.push(version.as_str());
    }
    if keys != wanted {
        return Err(format!("the keys of the header are {keys:?}"));
    }
    let value = |key: &str| {
        hash.get(&Yaml::String(key.to_owned()))
            .and_then(Yaml::as_str)
    };
    let kind = if readme { "Map" } else { "Part" };
    if value("type") != Some(kind) || value(&format) != Some("1") {
        return Err("the type or the format of the header is wrong".to_owned());
    }
    if readme {
        if value(&version) != Some(VERSION) {
            return Err("the version of the README is wrong".to_owned());
        }
    } else if value("description") != summary {
        return Err(format!(
            "the description {:?} is not the summary {summary:?}",
            value("description")
        ));
    }
    Ok(())
}

/// Check 3: each relative link of a page names a file that exists: a map
/// file, or a file of `repo/`. The lines of a quote are text from the
/// code, so their links are not the links of the tool.
fn links(text: &str, page: &str, paths: &HashSet<&str>, repo: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let folder = map_folder();
    for line in text.lines().filter(|line| !line.starts_with('>')) {
        let mut rest = line;
        while let Some(at) = rest.find("](") {
            rest = &rest[at + 2..];
            let Some(end) = rest.find(')') else { break };
            let target = &rest[..end];
            rest = &rest[end..];
            let path = target.split('#').next().unwrap_or(target);
            let Some(resolved) = resolve(&format!("{folder}/{page}"), &decode(path)) else {
                found.push(format!("the link {target} goes above the root"));
                continue;
            };
            let exists = match resolved.strip_prefix(&format!("{folder}/")) {
                Some(inside) => paths.contains(inside),
                None => repo.join(&resolved).is_file(),
            };
            if !exists {
                found.push(format!("the link {target} names no file ({resolved})"));
            }
        }
    }
    found
}

/// The path of a relative link from the page, from the root.
fn resolve(page: &str, target: &str) -> Option<String> {
    let mut pieces: Vec<&str> = page.split('/').collect();
    pieces.pop();
    for piece in target.split('/') {
        match piece {
            ".." => {
                pieces.pop()?;
            }
            "." | "" => {}
            _ => pieces.push(piece),
        }
    }
    Some(pieces.join("/"))
}

/// The bytes of `%XX` escapes.
fn decode(target: &str) -> String {
    let bytes = target.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        match (bytes[at], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The rule of the texts of `notLookedFor` (09c): none has `*`, a
/// backtick, `[`, `]`, `<`, `>`, `\`, `~`, `#`, `|`, a `_` at the start
/// or at the end of a word, or a text of the form `:word:`.
pub fn not_looked_for_texts(map: &Map) -> Vec<String> {
    let mut found = Vec::new();
    for entry in &map.not_looked_for {
        let text = &entry.text;
        let bad_char = text.contains(['*', '`', '[', ']', '<', '>', '\\', '~', '#', '|']);
        let bad_underscore = text
            .split(|c: char| c.is_whitespace())
            .any(|word| word.starts_with('_') || word.ends_with('_'));
        let pieces: Vec<&str> = text.split(':').collect();
        let inner = pieces.get(1..pieces.len().saturating_sub(1)).unwrap_or(&[]);
        let emoji = inner.iter().any(|word| {
            !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
        if bad_char || bad_underscore || emoji {
            found.push(format!(
                "the text of notLookedFor {text:?} is not safe markdown"
            ));
        }
    }
    found
}

#[test]
fn the_checks_of_09e_find_a_broken_file() {
    assert!(byte_rules("a\n").is_empty());
    assert_eq!(byte_rules("a \n\n\n\tb\r\n\n").len(), 5);
    assert!(header("---\ntype: Map\n---\n", true, None).is_err());
    let paths = HashSet::from(["README.md", "crate/a.md"]);
    let text = "[a](crate/a.md) [b](crate/b.md)\n> [c](nothing.md)\n";
    assert_eq!(links(text, "README.md", &paths, Path::new("/")).len(), 1);
    let mut map = Map {
        format: 1,
        parts: Vec::new(),
        relations: Vec::new(),
        not_looked_for: Vec::new(),
    };
    for text in ["a *b*", "a :tada: b", "_a b", "a `b`", "ok: a, b"] {
        map.not_looked_for.push(ikarita_model::NotLookedFor {
            text: text.to_owned(),
            place: None,
        });
    }
    assert_eq!(not_looked_for_texts(&map).len(), 4);
}
