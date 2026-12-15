//! The layout of the locked bytes, version 1 (14d, "The steps of the
//! tool", step 5):
//!
//! | Offset | Length | Content |
//! | --- | --- | --- |
//! | 0 | 4 | the magic and version `IKS1` |
//! | 4 | 12 | the nonce |
//! | 16 | n | the ciphertext |
//! | 16 + n | 16 | the tag |

/// The magic and version of the layout: the ASCII text `IKS1`. It is also
/// the additional authenticated data of AES-256-GCM, so a changed magic
/// fails the check of the tag.
pub const MAGIC: [u8; 4] = *b"IKS1";

/// The length of the key: 32 bytes (256 bits).
pub const KEY_LEN: usize = 32;

/// The length of the nonce: 12 bytes (96 bits).
pub const NONCE_LEN: usize = 12;

/// The length of the tag: 16 bytes (128 bits).
pub const TAG_LEN: usize = 16;

/// The length of the magic and the nonce, before the ciphertext.
pub const HEADER_LEN: usize = MAGIC.len() + NONCE_LEN;

/// The smallest valid locked item: an empty ciphertext.
pub const MIN_LOCKED: usize = HEADER_LEN + TAG_LEN;

/// The largest plain text that the tool locks: 32 MiB (14d, step 1). The
/// view also stops a decompression at this size (14d, "The steps of the
/// view", step 4).
pub const MAX_PLAIN: usize = 33_554_432;

/// The largest locked item: 2 MiB (14d, step 6; the limit of the share
/// service, 14b).
pub const MAX_LOCKED: usize = 2_097_152;

/// True when `bytes` start with the magic of version 1. The share service
/// checks only this (14d, "A new version of the layout").
#[must_use]
pub fn has_magic(bytes: &[u8]) -> bool {
    bytes.starts_with(&MAGIC)
}
