//! The lines of a `go.mod` that the reader needs when `go` cannot answer
//! (05a): the module path, the Go version and the ignored folders.

/// What a `go.mod` says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GoMod {
    pub path: String,
    /// The version of the line `go`.
    pub version: Option<String>,
    /// The folders of the lines `ignore` (Go 1.25): `./x` from the module
    /// folder, or `x` at each depth.
    ignored: Vec<String>,
}

/// The words that can start a line of a `go.mod`.
const WORDS: [&str; 10] = [
    "module",
    "go",
    "toolchain",
    "godebug",
    "require",
    "replace",
    "exclude",
    "retract",
    "tool",
    "ignore",
];

/// The first fault of a `go.mod`: its line and its reason.
pub(crate) type Fault = (Option<u32>, &'static str);

/// The `go.mod`.
///
/// # Errors
///
/// Its fault, when it has no module path or a line that this reader does
/// not know: then the file can be broken.
pub(crate) fn read(text: &str) -> Result<GoMod, Fault> {
    let mut found = GoMod::default();
    let mut block: Option<&str> = None;
    for (number, line) in (1..).zip(text.lines()) {
        let fault = |reason| (Some(number), reason);
        let line = line.split("//").next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let (word, rest) = match block {
            Some(_) if line == ")" => {
                block = None;
                continue;
            }
            Some(word) => (word, line),
            None => {
                let end = line.find([' ', '\t', '(']).unwrap_or(line.len());
                let (word, rest) = line.split_at(end);
                let word = WORDS.into_iter().find(|known| *known == word);
                let word = word.ok_or(fault("a line starts with a word that go does not know"))?;
                let rest = rest.trim();
                if rest == "(" {
                    block = Some(word);
                    continue;
                }
                (word, rest)
            }
        };
        let value = || {
            let value = rest.trim_matches(['"', '`']);
            (!value.is_empty() && !value.contains([' ', '\t']))
                .then(|| value.to_owned())
                .ok_or(fault("the value of the line is not valid"))
        };
        match word {
            "module" => found.path = value()?,
            "go" => found.version = Some(value()?),
            "ignore" => found.ignored.push(value()?),
            _ => {}
        }
    }
    if block.is_some() {
        return Err((None, "a block has no end"));
    }
    if found.path.is_empty() {
        return Err((None, "it has no line module"));
    }
    Ok(found)
}

impl GoMod {
    /// True when a line `ignore` names the folder, given from the module
    /// folder, or a folder above it.
    pub fn ignores(&self, folder: &str) -> bool {
        self.ignored.iter().any(|ignored| {
            let (at, start) = match ignored.strip_prefix("./") {
                Some(rest) => (rest, true),
                None => (ignored.as_str(), false),
            };
            let at = format!("/{}/", at.trim_matches('/'));
            let folder = format!("/{folder}/");
            if start {
                folder.starts_with(&at)
            } else {
                folder.contains(&at)
            }
        })
    }
}

#[cfg(test)]
mod tests;
