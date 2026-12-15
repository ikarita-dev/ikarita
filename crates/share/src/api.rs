//! The API version 1 of the share service (14b): the routes, the headers,
//! the forms of the values of the headers and of an identifier, and the
//! limits. The share service checks each request with these functions,
//! and the tool (`share`, `unshare`, 14c) makes its requests with them.

/// The name of the tool, for the headers and the messages.
pub use ikarita_model::NAME;

/// The route of the shares: `POST` stores one; `<route>/<id>` reads or
/// deletes one.
pub const SHARES_ROUTE: &str = "/api/v1/shares";

/// The prefix of the path of a shared page: `/s/<id>`.
pub const PAGE_PREFIX: &str = "/s/";

/// The length of an identifier: 16 random bytes as base64url with no
/// padding.
pub const ID_LEN: usize = 22;

/// The length of a delete token: 32 random bytes as base64url with no
/// padding.
pub const TOKEN_LEN: usize = 43;

/// The length of the hash of a delete token: SHA-256 as lowercase
/// hexadecimal.
pub const DELETE_HASH_LEN: usize = 64;

/// The days that a link lives: the default and the largest (D85).
pub const DEFAULT_DAYS: u32 = 30;
/// The largest number of days.
pub const MAX_DAYS: u32 = 90;

/// The longest version text in the header of the version.
pub const MAX_VERSION_LEN: usize = 64;

/// The seconds of `Retry-After` of each answer `429`.
pub const RETRY_AFTER: u32 = 60;

/// The name of a header of the API: the name with its first letter in
/// capital, `-`, then `suffix` (16a), for example the header of the
/// version.
#[must_use]
pub fn header(suffix: &str) -> String {
    let mut chars = NAME.chars();
    let first = chars.next().map(|c| c.to_ascii_uppercase());
    format!(
        "{}{}-{suffix}",
        first.map(String::from).unwrap_or_default(),
        chars.as_str()
    )
}

/// A character of base64url (RFC 4648, section 5).
fn is_base64url(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'-' || c == b'_'
}

/// True for an identifier: 22 characters of base64url.
#[must_use]
pub fn is_id(text: &str) -> bool {
    text.len() == ID_LEN && text.bytes().all(is_base64url)
}

/// True for a delete token: 43 characters of base64url.
#[must_use]
pub fn is_delete_token(text: &str) -> bool {
    text.len() == TOKEN_LEN && text.bytes().all(is_base64url)
}

/// True for the hash of a delete token: 64 lowercase hexadecimal
/// characters.
#[must_use]
pub fn is_delete_hash(text: &str) -> bool {
    text.len() == DELETE_HASH_LEN
        && text
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// True for a version of the tool in the header: 1 to 64 characters of
/// `0`–`9`, `a`–`z`, `A`–`Z`, `.`, `-`, `+`, not first `.`. So a version
/// is also a safe name of a folder of the views.
#[must_use]
pub fn is_version(text: &str) -> bool {
    (1..=MAX_VERSION_LEN).contains(&text.len())
        && !text.starts_with('.')
        && text
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'+'))
}

/// The number of days of the header: a whole number from 1 to 90 in its
/// plain decimal form (no sign, no leading zero, no space), else `None`.
#[must_use]
pub fn days(text: &str) -> Option<u32> {
    if text.is_empty() || text.len() > 2 || text.starts_with('0') {
        return None;
    }
    if !text.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let days: u32 = text.parse().ok()?;
    (1..=MAX_DAYS).contains(&days).then_some(days)
}

#[cfg(test)]
mod tests {
    use super::{days, header, is_delete_hash, is_delete_token, is_id, is_version};

    #[test]
    fn a_header_has_the_name_with_a_capital() {
        let mut capital = super::NAME.to_owned();
        capital[..1].make_ascii_uppercase();
        assert_eq!(header("Delete-Hash"), format!("{capital}-Delete-Hash"));
    }

    #[test]
    fn an_identifier_is_22_characters_of_base64url() {
        assert!(is_id("3q2-7wAAAAC-ASNFZ4mrzQ"));
        assert!(!is_id("3q2-7wAAAAC-ASNFZ4mrz"));
        assert!(!is_id("3q2-7wAAAAC-ASNFZ4mrzQA"));
        assert!(!is_id("3q2+7wAAAAC-ASNFZ4mrzQ"));
        assert!(!is_id("3q2.7wAAAAC-ASNFZ4mrzQ"));
    }

    #[test]
    fn a_delete_token_is_43_characters_of_base64url() {
        assert!(is_delete_token(
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8"
        ));
        assert!(!is_delete_token(
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh"
        ));
        assert!(!is_delete_token(
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8="
        ));
    }

    #[test]
    fn a_delete_hash_is_64_lowercase_hexadecimal_characters() {
        assert!(is_delete_hash(&"0a".repeat(32)));
        assert!(!is_delete_hash(&"0A".repeat(32)));
        assert!(!is_delete_hash(&"0a".repeat(31)));
        assert!(!is_delete_hash(&"0g".repeat(32)));
    }

    #[test]
    fn a_version_has_the_characters_of_14b() {
        for good in [
            "0.1.0",
            "0.1.0-alpha.2",
            "1.0.0+build.5",
            "a",
            &"9".repeat(64),
        ] {
            assert!(is_version(good), "{good}");
        }
        for bad in ["", ".1", "../x", "0.1/0", "0.1 0", "0_1", &"9".repeat(65)] {
            assert!(!is_version(bad), "{bad}");
        }
    }

    #[test]
    fn days_are_a_plain_whole_number_from_1_to_90() {
        assert_eq!(days("1"), Some(1));
        assert_eq!(days("30"), Some(30));
        assert_eq!(days("90"), Some(90));
        for bad in ["", "0", "91", "01", "+5", "-1", " 5", "5 ", "1.5", "100"] {
            assert_eq!(days(bad), None, "{bad}");
        }
    }
}
