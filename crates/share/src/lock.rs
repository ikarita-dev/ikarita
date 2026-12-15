//! The lock of a snapshot (14d): raw DEFLATE at the best level, then
//! AES-256-GCM with a new key and a new nonce from the random source of
//! the system, and the additional authenticated data `IKS1`. The key stays
//! in memory, for the link only (D83, D85).

use std::fmt;
use std::io::{Read, Write};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;

use crate::layout::{HEADER_LEN, KEY_LEN, MAGIC, MAX_LOCKED, MAX_PLAIN, MIN_LOCKED, NONCE_LEN};

/// The key of a share: 32 bytes. It never leaves the memory except in the
/// link, so its `Debug` form never shows it.
#[derive(Clone, PartialEq, Eq)]
pub struct Key([u8; KEY_LEN]);

impl Key {
    /// A key of the given bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(bytes)
    }

    /// The bytes of the key.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }

    /// The key in a link: base64url with no padding, 43 characters (14a).
    #[must_use]
    pub fn text(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(..)")
    }
}

/// A locked snapshot: the locked bytes, and the key that opens them.
#[derive(Debug)]
pub struct Locked {
    /// The key, for the link only.
    pub key: Key,
    /// The locked bytes of the layout `IKS1`.
    pub bytes: Vec<u8>,
}

/// Why the tool cannot lock a snapshot.
#[derive(Debug, PartialEq, Eq)]
pub enum LockError {
    /// The plain text has more than 32 MiB: `too-large` (14c). The value
    /// is its size in bytes.
    PlainTooLarge(usize),
    /// The locked bytes have more than 2 MiB: `too-large` (14c). The value
    /// is their size in bytes.
    LockedTooLarge(usize),
    /// The random source of the system failed.
    Random(String),
    /// AES-256-GCM refused the input (never for a valid size).
    Cipher,
}

impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PlainTooLarge(size) => write!(
                f,
                "the map is {size} bytes before the lock; the limit is {MAX_PLAIN} bytes (32 MiB)"
            ),
            Self::LockedTooLarge(size) => write!(
                f,
                "the locked map is {size} bytes; the limit is {MAX_LOCKED} bytes (2 MiB)"
            ),
            Self::Random(message) => write!(f, "the random source of the system failed: {message}"),
            Self::Cipher => f.write_str("the encryption failed"),
        }
    }
}

impl std::error::Error for LockError {}

/// Why locked bytes cannot be unlocked.
#[derive(Debug, PartialEq, Eq)]
pub enum UnlockError {
    /// The bytes are shorter than 32 bytes, have another magic, do not
    /// decompress, or decompress to more than 32 MiB.
    Damaged,
    /// The check of the tag failed: a wrong key, or damaged bytes. Nobody
    /// can tell the two apart (14d, "The steps of the view", step 3).
    WrongKeyOrDamaged,
}

impl fmt::Display for UnlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Damaged => "the locked bytes are damaged",
            Self::WrongKeyOrDamaged => {
                "the key does not open the locked bytes, or they are damaged"
            }
        })
    }
}

impl std::error::Error for UnlockError {}

/// The compressed text of a plain text: raw DEFLATE (RFC 1951, no header,
/// no checksum) at the best level (14d, step 2).
#[must_use]
pub fn compress(plain: &[u8]) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    // A write to a `Vec` never fails.
    encoder.write_all(plain).expect("a write to memory");
    encoder.finish().expect("a write to memory")
}

/// Locks a plain text (14d, "The steps of the tool"): checks its size,
/// compresses it, takes a new key and a new nonce, and encrypts.
///
/// # Errors
/// `PlainTooLarge` or `LockedTooLarge` (`too-large`), or `Random` when the
/// random source of the system fails.
pub fn lock(plain: &[u8]) -> Result<Locked, LockError> {
    if plain.len() > MAX_PLAIN {
        return Err(LockError::PlainTooLarge(plain.len()));
    }
    let compressed = compress(plain);
    let mut key = [0_u8; KEY_LEN];
    let mut nonce = [0_u8; NONCE_LEN];
    getrandom::fill(&mut key).map_err(|error| LockError::Random(error.to_string()))?;
    getrandom::fill(&mut nonce).map_err(|error| LockError::Random(error.to_string()))?;
    let key = Key(key);
    let bytes = lock_compressed(&compressed, &key, nonce)?;
    Ok(Locked { key, bytes })
}

/// The locked bytes of a compressed text with a given key and nonce (14d,
/// steps 4 to 6). Only `lock` and the test vector call it: a key and a
/// nonce are never used two times (D83).
///
/// # Errors
/// `LockedTooLarge` when the locked bytes have more than 2 MiB.
pub fn lock_compressed(
    compressed: &[u8],
    key: &Key,
    nonce: [u8; NONCE_LEN],
) -> Result<Vec<u8>, LockError> {
    let size = MIN_LOCKED + compressed.len();
    if size > MAX_LOCKED {
        return Err(LockError::LockedTooLarge(size));
    }
    let cipher = Aes256Gcm::new(&key.0.into());
    // The ciphertext with the tag after it: the order of the layout.
    let sealed = cipher
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: compressed,
                aad: &MAGIC,
            },
        )
        .map_err(|_| LockError::Cipher)?;
    let mut bytes = Vec::with_capacity(size);
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&nonce);
    bytes.extend_from_slice(&sealed);
    Ok(bytes)
}

/// Unlocks locked bytes: the steps 1 to 4 of the view in Rust (14d), for
/// the tests of the tool.
///
/// # Errors
/// `Damaged` or `WrongKeyOrDamaged`.
pub fn unlock(locked: &[u8], key: &Key) -> Result<Vec<u8>, UnlockError> {
    if locked.len() < MIN_LOCKED || !locked.starts_with(&MAGIC) {
        return Err(UnlockError::Damaged);
    }
    let mut nonce = [0_u8; NONCE_LEN];
    nonce.copy_from_slice(&locked[MAGIC.len()..HEADER_LEN]);
    let compressed = Aes256Gcm::new(&key.0.into())
        .decrypt(
            &Nonce::from(nonce),
            Payload {
                msg: &locked[HEADER_LEN..],
                aad: &MAGIC,
            },
        )
        .map_err(|_| UnlockError::WrongKeyOrDamaged)?;
    let mut plain = Vec::new();
    let limit = u64::try_from(MAX_PLAIN).map_or(u64::MAX, |max| max + 1);
    DeflateDecoder::new(compressed.as_slice())
        .take(limit)
        .read_to_end(&mut plain)
        .map_err(|_| UnlockError::Damaged)?;
    if plain.len() > MAX_PLAIN {
        return Err(UnlockError::Damaged);
    }
    Ok(plain)
}
