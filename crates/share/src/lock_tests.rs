//! The tests of the lock (14d, "Tests"): the test vector, a changed byte at
//! each offset, a new key and nonce at each run, and the limits of size.

use super::{
    Key, LockError, MAX_LOCKED, MAX_PLAIN, MIN_LOCKED, UnlockError, compress, has_magic, lock,
    lock_compressed, unlock,
};

/// One field of the test vector, as bytes.
fn field(name: &str) -> Vec<u8> {
    let vector: serde_json::Value =
        serde_json::from_str(include_str!("../testdata/lock-vector.json")).expect("the vector");
    let hex = vector[name].as_str().expect("a field of the vector");
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal"))
        .collect()
}

fn text_field(name: &str) -> String {
    let vector: serde_json::Value =
        serde_json::from_str(include_str!("../testdata/lock-vector.json")).expect("the vector");
    vector[name]
        .as_str()
        .expect("a field of the vector")
        .to_owned()
}

fn vector_key() -> Key {
    Key::from_bytes(field("key").try_into().expect("32 bytes"))
}

fn vector_nonce() -> [u8; 12] {
    field("nonce").try_into().expect("12 bytes")
}

#[test]
fn the_lock_of_the_test_vector_gives_its_locked_bytes() {
    let locked =
        lock_compressed(&field("compressed"), &vector_key(), vector_nonce()).expect("the lock");
    assert_eq!(locked, field("locked"));
    let mut parts = field("aad");
    parts.extend(field("nonce"));
    parts.extend(field("ciphertext"));
    parts.extend(field("tag"));
    assert_eq!(locked, parts, "the layout of 14d");
    assert_eq!(locked.len(), 49);
    assert!(has_magic(&locked));
}

#[test]
fn the_key_of_the_test_vector_has_its_text_in_a_link() {
    assert_eq!(vector_key().text(), text_field("keyText"));
    assert_eq!(vector_key().text().len(), 43);
    assert_eq!(format!("{:?}", vector_key()), "Key(..)");
}

#[test]
fn the_unlock_of_the_test_vector_gives_its_plain_text() {
    assert_eq!(unlock(&field("locked"), &vector_key()), Ok(field("plain")));
}

#[test]
fn the_compression_is_raw_deflate_that_gives_the_plain_text_again() {
    let plain = field("plain");
    let compressed = compress(&plain);
    // No zlib header (78 xx) and no gzip header (1f 8b).
    assert_ne!(compressed[0], 0x78);
    assert_ne!(compressed[0], 0x1f);
    let locked = lock_compressed(&compressed, &vector_key(), vector_nonce()).expect("the lock");
    assert_eq!(unlock(&locked, &vector_key()), Ok(plain));
}

#[test]
fn a_changed_byte_at_each_offset_makes_the_unlock_fail() {
    let locked = field("locked");
    for at in 0..locked.len() {
        let mut changed = locked.clone();
        changed[at] ^= 0x01;
        let expected = if at < 4 {
            UnlockError::Damaged
        } else {
            UnlockError::WrongKeyOrDamaged
        };
        assert_eq!(
            unlock(&changed, &vector_key()),
            Err(expected),
            "offset {at}"
        );
    }
    let mut other = *vector_key().bytes();
    other[31] ^= 0x01;
    assert_eq!(
        unlock(&locked, &Key::from_bytes(other)),
        Err(UnlockError::WrongKeyOrDamaged)
    );
}

#[test]
fn locked_bytes_shorter_than_32_bytes_are_damaged() {
    let empty = lock_compressed(&[], &vector_key(), vector_nonce()).expect("the lock");
    assert_eq!(empty.len(), MIN_LOCKED);
    // An empty compressed text is not raw DEFLATE: the tag is right, the
    // decompression fails.
    assert_eq!(unlock(&empty, &vector_key()), Err(UnlockError::Damaged));
    assert_eq!(
        unlock(&empty[..MIN_LOCKED - 1], &vector_key()),
        Err(UnlockError::Damaged)
    );
}

#[test]
fn two_runs_of_the_lock_give_two_keys_and_two_nonces() {
    let plain = field("plain");
    let first = lock(&plain).expect("the lock");
    let second = lock(&plain).expect("the lock");
    assert_ne!(first.key, second.key);
    assert_ne!(first.bytes[4..16], second.bytes[4..16]);
    assert_eq!(unlock(&first.bytes, &first.key), Ok(plain.clone()));
    assert_eq!(unlock(&second.bytes, &second.key), Ok(plain));
}

#[test]
fn a_plain_text_of_more_than_32_mib_is_refused() {
    assert_eq!(
        lock(&vec![b' '; MAX_PLAIN + 1]).map(|_| ()),
        Err(LockError::PlainTooLarge(MAX_PLAIN + 1))
    );
    let largest = lock(&vec![b' '; MAX_PLAIN]).expect("32 MiB is allowed");
    assert_eq!(
        unlock(&largest.bytes, &largest.key).map(|p| p.len()),
        Ok(MAX_PLAIN)
    );
}

#[test]
fn locked_bytes_of_more_than_2_mib_are_refused() {
    let largest = vec![0_u8; MAX_LOCKED - MIN_LOCKED];
    let locked = lock_compressed(&largest, &vector_key(), vector_nonce()).expect("2 MiB");
    assert_eq!(locked.len(), MAX_LOCKED);
    assert_eq!(
        lock_compressed(
            &[0_u8; MAX_LOCKED - MIN_LOCKED + 1],
            &vector_key(),
            vector_nonce()
        ),
        Err(LockError::LockedTooLarge(MAX_LOCKED + 1))
    );
}

#[test]
fn a_decompression_of_more_than_32_mib_is_damaged() {
    let compressed = compress(&vec![b' '; MAX_PLAIN + 1]);
    let locked = lock_compressed(&compressed, &vector_key(), vector_nonce()).expect("small");
    assert_eq!(unlock(&locked, &vector_key()), Err(UnlockError::Damaged));
}
