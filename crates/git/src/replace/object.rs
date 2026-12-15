//! The bytes of a commit object (`git cat-file commit`): its headers, its
//! message, an identity line and the signature. The tool reads the
//! identities here and never from `git log`, so no `log.*` setting can
//! change them (11e).

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

/// A commit object: the header lines and the message.
pub(super) struct Object<'a> {
    headers: &'a [u8],
    pub(super) message: &'a [u8],
}

/// The name, the e-mail and the date of an `author` or `committer` line,
/// as the variables `GIT_*_NAME`, `GIT_*_EMAIL` and `GIT_*_DATE` take
/// them; the bytes stay as they are (a name that is not UTF-8 is kept).
pub(super) struct Identity {
    pub(super) name: OsString,
    pub(super) email: OsString,
    pub(super) date: OsString,
}

impl<'a> Object<'a> {
    pub(super) fn parse(raw: &'a [u8]) -> Object<'a> {
        match raw.windows(2).position(|pair| pair == b"\n\n") {
            Some(at) => Object {
                headers: &raw[..at],
                message: &raw[at + 2..],
            },
            None => Object {
                headers: raw,
                message: b"",
            },
        }
    }

    /// The headers, each with the lines that go on with a space after it.
    fn fields(&self) -> Vec<(&'a [u8], Vec<&'a [u8]>)> {
        let mut fields: Vec<(&[u8], Vec<&[u8]>)> = Vec::new();
        for line in self.headers.split(|byte| *byte == b'\n') {
            match (line.strip_prefix(b" "), fields.last_mut()) {
                (Some(more), Some((_, lines))) => lines.push(more),
                _ => {
                    let end = line
                        .iter()
                        .position(|byte| *byte == b' ')
                        .unwrap_or(line.len());
                    let value = line.get(end + 1..).unwrap_or_default();
                    fields.push((&line[..end], vec![value]));
                }
            }
        }
        fields
    }

    /// The name of the first header that the replacement would lose: each
    /// header other than `tree`, `parent`, `author`, `committer` and those
    /// that start with `gpgsig`.
    pub(super) fn other_header(&self) -> Option<String> {
        self.fields()
            .into_iter()
            .map(|(name, _)| name)
            .find(|name| {
                !name.is_empty()
                    && !matches!(*name, b"tree" | b"parent" | b"author" | b"committer")
                    && !is_signature(name)
            })
            .map(|name| String::from_utf8_lossy(name).into_owned())
    }

    /// The value of the first signature header (`gpgsig`,
    /// `gpgsig-sha256`), its lines joined with line ends.
    pub(super) fn signature(&self) -> Option<Vec<u8>> {
        self.fields()
            .into_iter()
            .find(|(name, _)| is_signature(name))
            .map(|(_, lines)| lines.join(&b'\n'))
    }

    /// The first `author` or `committer` line, split as git splits it:
    /// the name up to the ` <`, the e-mail up to the last `>`, then the
    /// seconds and the zone, which become `@<seconds> <zone>`.
    pub(super) fn identity(&self, header: &[u8]) -> Option<Identity> {
        let (_, lines) = self
            .fields()
            .into_iter()
            .find(|(name, _)| *name == header)?;
        let line = *lines.first()?;
        let open = line.iter().position(|byte| *byte == b'<')?;
        let close = line.iter().rposition(|byte| *byte == b'>')?;
        let name = line[..open].strip_suffix(b" ")?;
        let email = line.get(open + 1..close)?;
        let date = line.get(close + 1..)?.strip_prefix(b" ")?;
        let mut parts = date.split(|byte| *byte == b' ');
        let (seconds, zone) = (parts.next()?, parts.next()?);
        let digits = |bytes: &[u8]| !bytes.is_empty() && bytes.iter().all(u8::is_ascii_digit);
        let zone_ok = zone.len() == 5 && matches!(zone[0], b'+' | b'-') && digits(&zone[1..]);
        if parts.next().is_some() || !digits(seconds) || !zone_ok {
            return None;
        }
        let mut when = b"@".to_vec();
        when.extend_from_slice(date);
        Some(Identity {
            name: OsString::from_vec(name.to_vec()),
            email: OsString::from_vec(email.to_vec()),
            date: OsString::from_vec(when),
        })
    }

    /// The headers and the message with no `tree` header and no signature
    /// header: two commits with the same value differ only in their tree
    /// and their signature (D160).
    pub(super) fn without_tree_and_signature(&self) -> Vec<u8> {
        let mut kept = Vec::new();
        for (name, lines) in self.fields() {
            if name == b"tree" || is_signature(name) {
                continue;
            }
            kept.extend_from_slice(name);
            kept.push(b' ');
            kept.extend_from_slice(&lines.join(&b"\n "[..]));
            kept.push(b'\n');
        }
        kept.push(b'\n');
        kept.extend_from_slice(self.message);
        kept
    }
}

fn is_signature(name: &[u8]) -> bool {
    name.starts_with(b"gpgsig")
}
