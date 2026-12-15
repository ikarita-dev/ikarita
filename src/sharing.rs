//! What `share` and `unshare` need besides the snapshot and the lock
//! (14a, 14c): the address of the service and the argument of `unshare`,
//! the requests to the service, the local record of the shares, and the
//! delete token.

pub mod address;
pub mod answer;
pub mod client;
pub mod record;

use ikarita_share::api::TOKEN_LEN;
use sha2::{Digest, Sha256};

/// A new delete token (14c, step 5): 32 bytes of the random source of the
/// system as base64url with no padding (43 characters).
///
/// # Errors
///
/// The message of the random source when it fails.
pub fn delete_token() -> Result<String, String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    let text = base64url(&bytes);
    debug_assert_eq!(text.len(), TOKEN_LEN);
    Ok(text)
}

/// The hash of a delete token: the SHA-256 of its ASCII bytes, as 64
/// lowercase hexadecimal characters (14c, step 5).
#[must_use]
pub fn delete_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Base64url with no padding (RFC 4648, section 5).
fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let value = chunk.iter().enumerate().fold(0_u32, |value, (at, byte)| {
            value | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..=chunk.len() {
            let index = (value >> (18 - 6 * at)) & 63;
            text.push(char::from(ALPHABET[index as usize]));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{base64url, delete_hash, delete_token};

    #[test]
    fn a_delete_token_and_its_hash() {
        // The token and the hash of the tests of the service (14b).
        let token: Vec<u8> = (0..32).collect();
        assert_eq!(
            base64url(&token),
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8"
        );
        assert_eq!(
            delete_hash("AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8"),
            "ea866a757e4c38babfa8127cbe9a409d3e1f93a00ff1488ff735fcf917afffd0"
        );
        let one = delete_token().expect("a token");
        let two = delete_token().expect("a token");
        assert_eq!(one.len(), 43);
        assert_ne!(one, two);
        assert!(ikarita_share::api::is_delete_token(&one));
    }

    #[test]
    fn base64url_of_each_length() {
        assert_eq!(base64url(b""), "");
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
    }
}
