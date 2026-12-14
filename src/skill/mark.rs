//! The mark of the tool in a `SKILL.md` (15, "The header"): the key
//! `<name>-version` inside `metadata`. A `SKILL.md` that has it, with the
//! `name` of the tool, was written by the tool.

use ikarita_model::NAME;
use yaml_rust2::YamlLoader;

/// The version of the mark when the bytes are a file of the tool (15,
/// "The steps for each target", step 4): the first line is `---`, the
/// lines up to the next line `---` parse as YAML, and that YAML has
/// `name: <name>` and a string at `metadata.<name>-version`. Else `None`:
/// a foreign file.
#[must_use]
pub fn mark(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.split('\n');
    if lines.next()? != "---" {
        return None;
    }
    let mut header = String::new();
    loop {
        let line = lines.next()?;
        if line == "---" {
            break;
        }
        header.push_str(line);
        header.push('\n');
    }
    let documents = YamlLoader::load_from_str(&header).ok()?;
    let yaml = documents.first()?;
    if yaml["name"].as_str()? != NAME {
        return None;
    }
    let key = format!("{NAME}-version");
    yaml["metadata"][key.as_str()].as_str().map(str::to_owned)
}
