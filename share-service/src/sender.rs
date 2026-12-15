//! The sender of a request, as the key of a rate limit (14b, "The limit
//! of requests"), and the check of a delete token.

use std::net::{Ipv4Addr, Ipv6Addr};

use sha2::{Digest, Sha256};

/// The sender of the header `CF-Connecting-IP`: an IPv4 address as it is;
/// an IPv6 address as its first 64 bits (`2001:db8:1:2::/64`); without the
/// header, or with a value that is not an address, `unknown`. The key is
/// given to the binding only, never stored or logged.
pub fn sender(header: Option<&str>) -> String {
    let Some(text) = header.map(str::trim) else {
        return "unknown".to_owned();
    };
    if let Ok(v4) = text.parse::<Ipv4Addr>() {
        return v4.to_string();
    }
    if let Ok(v6) = text.parse::<Ipv6Addr>() {
        let s = v6.segments();
        return format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3]);
    }
    "unknown".to_owned()
}

/// The SHA-256 of the ASCII bytes of a token, as 64 lowercase hexadecimal
/// characters.
pub fn delete_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// True when the hash of the token is the stored hash, compared in
/// constant time (14b, "DELETE").
pub fn token_matches(token: &str, stored: &str) -> bool {
    let made = delete_hash(token);
    if made.len() != stored.len() {
        return false;
    }
    made.bytes()
        .zip(stored.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

#[cfg(test)]
mod tests {
    use super::{delete_hash, sender, token_matches};

    #[test]
    fn the_sender_is_the_address_or_its_first_64_bits() {
        assert_eq!(sender(Some("203.0.113.7")), "203.0.113.7");
        assert_eq!(sender(Some("2001:db8:1:2:3:4:5:6")), "2001:db8:1:2::/64");
        assert_eq!(sender(Some("2001:0db8:0001:0002::1")), "2001:db8:1:2::/64");
        assert_eq!(sender(Some("::1")), "0:0:0:0::/64");
        assert_eq!(sender(None), "unknown");
        assert_eq!(sender(Some("not an address")), "unknown");
    }

    #[test]
    fn the_delete_hash_is_the_sha256_in_hexadecimal() {
        // SHA-256 of "abc" (FIPS 180-2).
        assert_eq!(
            delete_hash("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn only_the_right_token_matches() {
        let token = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
        let stored = delete_hash(token);
        assert!(token_matches(token, &stored));
        assert!(!token_matches(
            "BAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8",
            &stored
        ));
        assert!(!token_matches(token, &stored[..63]));
    }
}
