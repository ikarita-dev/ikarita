//! The content policy of the local page (12g, "The content policy"): a
//! `<meta http-equiv="Content-Security-Policy">` that allows no outside
//! source, and only the inline script and style blocks of the page, each
//! by the SHA-256 hash of its exact text. So no inline event handler, no
//! other inline block and no `style` attribute runs.

use sha2::{Digest, Sha256};

/// The text of an inline block as the browser reads it: the HTML parser
/// turns each CR LF and each lone CR into LF before it reads the block,
/// so the page holds LF only and the hash is of the same bytes.
#[must_use]
pub fn inline_text(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// The source of a hash in a policy: `'sha256-<base64 of the hash>'`.
#[must_use]
pub fn hash_source(text: &str) -> String {
    format!("'sha256-{}'", base64(&Sha256::digest(text.as_bytes())))
}

/// The policy for the texts of the inline scripts and styles of a page;
/// with a share service, the page may also send requests to it, and to
/// nothing else (`connect-src`, D192).
#[must_use]
pub fn policy(scripts: &[&str], styles: &[&str], service: Option<&str>) -> String {
    let sources = |texts: &[&str]| -> String {
        texts
            .iter()
            .map(|text| hash_source(text))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let connect = service.map_or_else(String::new, |service| format!(" connect-src {service};"));
    format!(
        "default-src 'none';{connect} script-src {}; style-src {}; base-uri 'none'; form-action 'none'; require-trusted-types-for 'script'; trusted-types 'none'",
        sources(scripts),
        sources(styles)
    )
}

/// The `<meta>` element of the policy.
#[must_use]
pub fn policy_meta(scripts: &[&str], styles: &[&str], service: Option<&str>) -> String {
    format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">",
        policy(scripts, styles, service)
    )
}

/// Standard base64 with `=` padding (RFC 4648, section 4), as a hash
/// source of a policy needs.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                text.push(char::from(ALPHABET[((n >> shift) & 63) as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{base64, hash_source, inline_text};

    #[test]
    fn base64_follows_rfc_4648() {
        // The test vectors of RFC 4648, section 10.
        for (bytes, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
    }

    #[test]
    fn a_hash_source_is_the_sha256_of_the_text_in_base64() {
        // SHA-256 of "abc" (FIPS 180-2), in base64.
        assert_eq!(
            hash_source("abc"),
            "'sha256-ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0='"
        );
    }

    #[test]
    fn an_inline_text_has_lf_only() {
        assert_eq!(inline_text("a\r\nb\rc\n"), "a\nb\nc\n");
    }
}
