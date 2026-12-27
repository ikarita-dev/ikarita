use super::*;

fn hash(number: usize) -> Source {
    let mut hash = [0; 32];
    hash[..8].copy_from_slice(&(number as u64).to_le_bytes());
    hash
}

/// The shard after a write and a read.
fn again(shard: &Shard) -> Shard {
    Shard::from_bytes(&shard.to_bytes().expect("a change"))
}

#[test]
fn a_reply_is_for_its_request_and_its_content() {
    let mut shard = Shard::from_bytes(b"");
    assert!(shard.is_read() && !shard.is_changed());
    assert_eq!(shard.to_bytes(), None);
    shard.keep(hash(1), hash(10), b"one");
    shard.keep(hash(1), hash(11), b"");
    shard.keep(hash(2), hash(10), b"two");
    let mut read = again(&shard);
    assert!(read.has(&hash(1)) && !read.has(&hash(3)));
    assert_eq!(read.reply(&hash(1), &hash(10)), Some(b"one".to_vec()));
    assert_eq!(read.reply(&hash(1), &hash(11)), Some(Vec::new()));
    assert_eq!(read.reply(&hash(2), &hash(10)), Some(b"two".to_vec()));
    assert_eq!(read.reply(&hash(2), &hash(11)), None);
    // The same reply again is no change.
    read.keep(hash(2), hash(10), b"two");
    assert_eq!(read.to_bytes(), None);
}

#[test]
fn a_file_that_is_not_whole_has_no_reply() {
    let mut shard = Shard::from_bytes(b"");
    shard.keep(hash(1), hash(10), &[7; 1000]);
    let bytes = shard.to_bytes().expect("a change");
    for end in 0..bytes.len() {
        assert!(!Shard::from_bytes(&bytes[..end]).has(&hash(1)), "{end}");
    }
    for at in 0..bytes.len() {
        let mut other = bytes.clone();
        other[at] ^= 0x41;
        let _ = Shard::from_bytes(&other);
    }
}

#[test]
fn a_file_that_is_too_large_after_its_expansion_has_no_reply() {
    let mut out = ZlibEncoder::new(Vec::new(), Compression::fast());
    out.write_all(&vec![0; MOST + HEAD]).expect("a write");
    let bytes = out.finish().expect("the bytes");
    assert!(bytes.len() < MOST / 100);
    assert!(!Shard::from_bytes(&bytes).has(&hash(0)));
}

#[test]
fn at_most_four_contents_of_one_request_and_the_oldest_go() {
    let mut shard = Shard::from_bytes(b"");
    for content in 0..6 {
        shard.keep(hash(1), hash(content), b"reply");
        shard = again(&shard);
    }
    let kept: Vec<bool> = (0..6)
        .map(|content| shard.reply(&hash(1), &hash(content)).is_some())
        .collect();
    assert_eq!(kept, [false, false, true, true, true, true]);
}

#[test]
fn the_old_replies_have_a_limit() {
    let mut shard = Shard::from_bytes(b"");
    // Another reply each time, as after 200 changes of large files.
    for number in 0..200 {
        shard.keep(hash(number), hash(0), &vec![1; 10_000]);
        shard = again(&shard);
    }
    let kept = (0..200).filter(|at| shard.has(&hash(*at))).count();
    assert!((40..60).contains(&kept), "{kept}");
    assert!(shard.has(&hash(199)));
}

#[test]
fn a_shard_that_does_not_compress_stays_under_its_limit() {
    let mut shard = Shard::from_bytes(b"");
    let mut state = 1_u64;
    for number in 0..100 {
        let reply: Vec<u8> = (0..100_000)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                (state >> 56) as u8
            })
            .collect();
        shard.keep(hash(number), hash(0), &reply);
    }
    let bytes = shard.to_bytes().expect("a change");
    assert!(bytes.len() <= MOST_ON_DISK && bytes.len() > MOST_ON_DISK / 4);
    assert!(Shard::from_bytes(&bytes).has(&hash(0)));
}
