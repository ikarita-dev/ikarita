//! The channel of a toolchain file of the repository (03e). `cargo` runs
//! in `/`, so that `rustup` reads no toolchain file of the repository: a
//! `path` toolchain is a program of the repository. The runner reads the
//! file itself and gives only a channel name to `rustup`, never a path.

use std::path::Path;

/// The longest channel name.
const LONGEST: usize = 100;

/// The channel of the nearest toolchain file from `folder` up to `root`,
/// both included, as `rustup` searches: in each folder `rust-toolchain`
/// first, then `rust-toolchain.toml`. The nearest file decides: a file
/// with a `path`, with no channel, or with a channel that is not a channel
/// name gives `None`.
pub(crate) fn channel_of(folder: &Path, root: &Path) -> Option<String> {
    if !folder.starts_with(root) {
        return None;
    }
    for at in folder.ancestors() {
        for name in ["rust-toolchain", "rust-toolchain.toml"] {
            if let Ok(text) = std::fs::read_to_string(at.join(name)) {
                let legacy = name == "rust-toolchain";
                return channel_in(&text, legacy).filter(|channel| is_channel(channel));
            }
        }
        if at == root {
            break;
        }
    }
    None
}

/// The channel of the text of a toolchain file. The legacy file can hold
/// one line, the channel, or the TOML of the other file.
fn channel_in(text: &str, legacy: bool) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if legacy
        && let [line] = lines.as_slice()
        && !line.contains('=')
        && !line.starts_with('[')
    {
        return Some((*line).to_owned());
    }
    let mut table = String::new();
    let mut channel = None;
    for line in lines {
        let line = line.split(" #").next().unwrap_or_default().trim();
        if line.starts_with('[') {
            table = line.to_owned();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match (table.as_str(), key.trim()) {
            ("[toolchain]", "path") => return None,
            ("[toolchain]", "channel") => channel = Some(unquoted(value.trim())?),
            _ => {}
        }
    }
    channel
}

/// The text of a TOML string in `"` or `'`, with no escape.
fn unquoted(value: &str) -> Option<String> {
    let quote = value.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let inner = value.strip_prefix(quote)?.strip_suffix(quote)?;
    (!inner.contains(quote) && !inner.contains('\\')).then(|| inner.to_owned())
}

/// True for a channel name of `rustup`: `stable`, `beta`, `nightly` or a
/// version `1.2` or `1.2.3`; then an optional date `-YYYY-MM-DD`; then an
/// optional target `-<letters, digits, _ and ->`. No `/`, no `\`, no `.`
/// outside the version, at most 100 bytes.
pub(crate) fn is_channel(text: &str) -> bool {
    if text.len() > LONGEST {
        return false;
    }
    let (base, rest) = text
        .split_once('-')
        .map_or((text, None), |(a, b)| (a, Some(b)));
    if !(matches!(base, "stable" | "beta" | "nightly") || is_version(base)) {
        return false;
    }
    let Some(rest) = rest else {
        return true;
    };
    let target = if is_date(rest.get(..10).unwrap_or_default()) {
        match rest.get(10..) {
            Some("") => return true,
            Some(after) => match after.strip_prefix('-') {
                Some(target) => target,
                None => return false,
            },
            None => return false,
        }
    } else {
        rest
    };
    !target.is_empty()
        && !target.starts_with('-')
        && target.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
        })
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    matches!(parts.len(), 2 | 3) && parts.iter().all(|part| is_number(part))
}

fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    matches!(parts.as_slice(), [y, m, d] if y.len() == 4 && m.len() == 2 && d.len() == 2
        && parts.iter().all(|part| is_number(part)))
}

#[cfg(test)]
mod tests;
