//! The key of the signature of a commit (11e, "The signature"): the
//! issuer of an OpenPGP signature, or the public key in an SSH signature.
//! The tool reads only the bytes of the signature; it checks nothing, so
//! no setting of the person is needed to read the key.

/// The key that made a signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Signer {
    /// The issuer of an OpenPGP signature: its fingerprint and its key ID,
    /// each when the signature names it.
    OpenPgp {
        fingerprint: Option<Vec<u8>>,
        key_id: Option<Vec<u8>>,
    },
    /// The public key (the SSH wire form) in an SSH signature.
    Ssh { key: Vec<u8> },
}

/// Why the key of a signature is not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unknown {
    /// A signature that is not OpenPGP or SSH (for example X.509).
    OtherKind,
    /// An OpenPGP or SSH signature whose bytes the tool cannot read.
    Unreadable,
}

impl Signer {
    /// The argument of `git commit-tree -S<key>` that signs with the same
    /// key: the fingerprint, else the key ID, in hexadecimal, with `!` so
    /// that gpg uses exactly that (sub)key. `None` for SSH: git signs with
    /// the default key, and the tool compares the key afterwards.
    pub(super) fn key_argument(&self) -> Option<String> {
        match self {
            Signer::OpenPgp {
                fingerprint,
                key_id,
            } => fingerprint
                .as_ref()
                .or(key_id.as_ref())
                .map(|key| format!("-S{}!", hex(key))),
            Signer::Ssh { .. } => None,
        }
    }

    /// Whether the two signatures were made with the same key.
    pub(super) fn same_key(&self, other: &Signer) -> bool {
        match (self, other) {
            (
                Signer::OpenPgp {
                    fingerprint: Some(one),
                    ..
                },
                Signer::OpenPgp {
                    fingerprint: Some(two),
                    ..
                },
            ) => one == two,
            (
                Signer::OpenPgp {
                    key_id: Some(one), ..
                },
                Signer::OpenPgp {
                    key_id: Some(two), ..
                },
            ) => one == two,
            (Signer::Ssh { key: one }, Signer::Ssh { key: two }) => one == two,
            _ => false,
        }
    }
}

/// The key of an armored signature, as git writes it in a `gpgsig`
/// header.
pub(super) fn signer(armored: &[u8]) -> Result<Signer, Unknown> {
    let text = std::str::from_utf8(armored).map_err(|_| Unknown::Unreadable)?;
    let mut lines = text.lines().map(str::trim_end);
    let first = lines.next().unwrap_or_default();
    let pgp = first == "-----BEGIN PGP SIGNATURE-----";
    if !pgp && first != "-----BEGIN SSH SIGNATURE-----" {
        return Err(Unknown::OtherKind);
    }
    let mut body: Vec<&str> = lines
        .take_while(|line| !line.starts_with("-----END "))
        .collect();
    if pgp {
        // The armor headers end at the first empty line; `=` starts the
        // checksum.
        let start = body
            .iter()
            .position(|line| line.is_empty())
            .map_or(0, |at| at + 1);
        body = body.split_off(start);
        body.retain(|line| !line.starts_with('='));
    }
    let bytes = base64(&body.concat()).ok_or(Unknown::Unreadable)?;
    let found = if pgp { openpgp(&bytes) } else { ssh(&bytes) };
    found.ok_or(Unknown::Unreadable)
}

/// The issuer of the first packet, an OpenPGP signature packet (RFC 9580,
/// 4.2 and 5.2): version 3 names a key ID; versions 4, 5 and 6 name a
/// fingerprint or a key ID in their subpackets.
fn openpgp(bytes: &[u8]) -> Option<Signer> {
    let body = packet_body(bytes)?;
    let version = *body.first()?;
    if version == 3 {
        let key_id = body.get(7..15)?.to_vec();
        return Some(Signer::OpenPgp {
            fingerprint: None,
            key_id: Some(key_id),
        });
    }
    let width = match version {
        4 | 5 => 2,
        6 => 4,
        _ => return None,
    };
    let mut at = 4;
    let (mut fingerprint, mut key_id) = (None, None);
    for _ in 0..2 {
        let length = number(body.get(at..at + width)?);
        let area = body.get(at + width..at + width + length)?;
        for (kind, data) in subpackets(area)? {
            match kind {
                33 if data.len() > 1 && fingerprint.is_none() => {
                    let key = data[1..].to_vec();
                    if key_id.is_none() {
                        key_id = id_of(data[0], &key);
                    }
                    fingerprint = Some(key);
                }
                16 if data.len() == 8 => key_id = Some(data.to_vec()),
                _ => {}
            }
        }
        at += width + length;
    }
    (fingerprint.is_some() || key_id.is_some()).then_some(Signer::OpenPgp {
        fingerprint,
        key_id,
    })
}

/// The key ID of a fingerprint: the last 8 bytes for version 4, the first
/// 8 bytes for versions 5 and 6.
fn id_of(version: u8, fingerprint: &[u8]) -> Option<Vec<u8>> {
    match version {
        4 => fingerprint.get(fingerprint.len().checked_sub(8)?..),
        5 | 6 => fingerprint.get(..8),
        _ => None,
    }
    .map(<[u8]>::to_vec)
}

/// The body of the first packet when it is a signature packet (tag 2), in
/// the new or the old form, with no partial length.
fn packet_body(bytes: &[u8]) -> Option<&[u8]> {
    let first = *bytes.first()?;
    if first & 0x80 == 0 {
        return None;
    }
    let (tag, start, length) = if first & 0x40 != 0 {
        let one = usize::from(*bytes.get(1)?);
        match one {
            0..=191 => (first & 0x3f, 2, one),
            192..=223 => (
                first & 0x3f,
                3,
                ((one - 192) << 8) + usize::from(*bytes.get(2)?) + 192,
            ),
            255 => (first & 0x3f, 6, number(bytes.get(2..6)?)),
            _ => return None,
        }
    } else {
        let width = match first & 3 {
            0 => 1,
            1 => 2,
            2 => 4,
            _ => return None,
        };
        (
            (first >> 2) & 0x0f,
            1 + width,
            number(bytes.get(1..1 + width)?),
        )
    };
    if tag != 2 {
        return None;
    }
    bytes.get(start..start + length)
}

/// The subpackets of an area: each type, with its critical bit removed,
/// and its data.
fn subpackets(mut area: &[u8]) -> Option<Vec<(u8, &[u8])>> {
    let mut all = Vec::new();
    while let Some(&one) = area.first() {
        let (start, length) = match one {
            0..=191 => (1, usize::from(one)),
            192..=254 => (
                2,
                ((usize::from(one) - 192) << 8) + usize::from(*area.get(1)?) + 192,
            ),
            255 => (5, number(area.get(1..5)?)),
        };
        let packet = area.get(start..start + length)?;
        let (&kind, data) = packet.split_first()?;
        all.push((kind & 0x7f, data));
        area = &area[start + length..];
    }
    Some(all)
}

/// The public key of an SSH signature (the `SSHSIG` form of OpenSSH):
/// the magic, a version of 4 bytes, then the key as a string.
fn ssh(bytes: &[u8]) -> Option<Signer> {
    let rest = bytes.strip_prefix(b"SSHSIG")?;
    let length = number(rest.get(4..8)?);
    let key = rest.get(8..8 + length)?.to_vec();
    (!key.is_empty()).then_some(Signer::Ssh { key })
}

/// A big-endian number of 1, 2 or 4 bytes.
fn number(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .fold(0, |total, byte| (total << 8) | usize::from(*byte))
}

/// The bytes of standard base64 text with optional `=` padding.
fn base64(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    let (mut bits, mut count) = (0u32, 0);
    for character in text.trim_end_matches('=').bytes() {
        let value = match character {
            b'A'..=b'Z' => character - b'A',
            b'a'..=b'z' => character - b'a' + 26,
            b'0'..=b'9' => character - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push(u8::try_from((bits >> count) & 0xff).ok()?);
        }
    }
    Some(bytes)
}

/// Upper-case hexadecimal.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02X}")).collect()
}
