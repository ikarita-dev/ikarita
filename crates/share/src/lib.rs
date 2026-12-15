//! The share format: the API version 1 and the layout of the locked bytes, with the lock as an option.
//!
//! The layout `IKS1` of the locked bytes and its limits are always here
//! (14d), because the share service checks the magic of each upload. The
//! lock itself (the compression, AES-256-GCM and the key) is only in the
//! feature `lock`, so that the service has no code that could read a
//! snapshot (D83, 16a).

#![forbid(unsafe_code)]

pub mod api;
mod layout;
#[cfg(feature = "lock")]
mod lock;

pub use layout::{
    HEADER_LEN, KEY_LEN, MAGIC, MAX_LOCKED, MAX_PLAIN, MIN_LOCKED, NONCE_LEN, TAG_LEN, has_magic,
};
#[cfg(feature = "lock")]
pub use lock::{Key, LockError, Locked, UnlockError, compress, lock, lock_compressed, unlock};

#[cfg(all(test, feature = "lock"))]
mod lock_tests;
