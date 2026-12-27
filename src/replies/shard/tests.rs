use super::*;

fn hash(number: usize) -> Source {
    let mut hash = [0; 32];
    hash[..8].copy_from_slice(&(number as u64).to_le_bytes());
    hash
}

/// The shard after a write and a read.
fn again(shard: &mut Shard) -> Shard {
    Shard::from_bytes(shard.packed().expect("a change"))
}

#[test]
fn a_reply_is_for_its_request_and_its_content() {
    let mut shard = Shard::from_bytes(Vec::new());
    assert!(shard.is_read() && !shard.is_changed());
    assert_eq!(shard.packed(), None);
    shard.keep(hash(1), hash(10), b"one");
    shard.keep(hash(1), hash(11), b"");
    shard.keep(hash(2), hash(10), b"two");
    let mut read = again(&mut shard);
    assert!(read.has(&hash(1)) && !read.has(&hash(3)));
    assert_eq!(read.reply(&hash(1), &hash(10)), Some(b"one".to_vec()));
    assert_eq!(read.reply(&hash(1), &hash(11)), Some(Vec::new()));
    assert_eq!(read.reply(&hash(2), &hash(10)), Some(b"two".to_vec()));
    assert_eq!(read.reply(&hash(2), &hash(11)), None);
    // The same reply again is no change.
    read.keep(hash(2), hash(10), b"two");
    assert_eq!(read.packed(), None);
}

#[test]
fn a_file_that_is_not_whole_has_no_reply() {
    let mut shard = Shard::from_bytes(Vec::new());
    shard.keep(hash(1), hash(10), &[7; 1000]);
    let bytes = shard.packed().expect("a change");
    for end in 0..bytes.len() {
        assert!(
            !Shard::from_bytes(bytes[..end].to_vec()).has(&hash(1)),
            "{end}"
        );
    }
    for at in 0..bytes.len() {
        let mut other = bytes.clone();
        other[at] ^= 0x41;
        let _ = Shard::from_bytes(other);
    }
}

#[test]
fn a_file_that_is_too_large_after_its_expansion_has_no_reply() {
    let mut out = ZlibEncoder::new(Vec::new(), Compression::fast());
    out.write_all(&vec![0; MOST + HEAD]).expect("a write");
    let bytes = out.finish().expect("the bytes");
    assert!(bytes.len() < MOST / 100);
    assert!(!Shard::from_bytes(bytes).has(&hash(0)));
}

#[test]
fn at_most_four_contents_of_one_request_and_the_oldest_go() {
    let mut shard = Shard::from_bytes(Vec::new());
    for content in 0..6 {
        shard.keep(hash(1), hash(content), b"reply");
        shard = again(&mut shard);
    }
    let kept: Vec<bool> = (0..6)
        .map(|content| shard.reply(&hash(1), &hash(content)).is_some())
        .collect();
    assert_eq!(kept, [false, false, true, true, true, true]);
}

#[test]
fn the_old_replies_have_a_limit() {
    let mut shard = Shard::from_bytes(Vec::new());
    // Another reply each time, as after 200 changes of large files.
    for number in 0..200 {
        shard.keep(hash(number), hash(0), &vec![1; 10_000]);
        shard = again(&mut shard);
    }
    let kept = (0..200).filter(|at| shard.has(&hash(*at))).count();
    assert!((40..60).contains(&kept), "{kept}");
    assert!(shard.has(&hash(199)));
}

#[test]
fn a_shard_that_does_not_compress_stays_under_its_limit() {
    let mut shard = Shard::from_bytes(Vec::new());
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
    let bytes = shard.packed().expect("a change");
    assert!(bytes.len() <= MOST_ON_DISK && bytes.len() > MOST_ON_DISK / 4);
    assert!(Shard::from_bytes(bytes).has(&hash(0)));
}

#[test]
fn a_freed_text_comes_back_for_a_second_look_and_for_the_write() {
    let mut shard = Shard::from_bytes(Vec::new());
    shard.keep(hash(1), hash(10), b"one");
    shard.keep(hash(2), hash(10), b"two");
    let mut read = again(&mut shard);
    read.keep(hash(3), hash(10), b"new");
    read.free();
    let texts = |shard: &Shard| -> Vec<bool> {
        let entries = shard.entries.iter().flatten();
        entries.map(|entry| entry.reply.is_some()).collect()
    };
    // The new one is in no file yet.
    assert_eq!(texts(&read), [false, false, true]);
    // A freed reply is known: no second entry.
    read.keep(hash(1), hash(10), b"one");
    assert_eq!(texts(&read), [false, false, true]);
    assert_eq!(read.reply(&hash(2), &hash(10)), Some(b"two".to_vec()));
    read.free();
    let mut written = again(&mut read);
    for (number, text) in [(1, "one"), (2, "two"), (3, "new")] {
        let reply = written.reply(&hash(number), &hash(10));
        assert_eq!(reply.as_deref(), Some(text.as_bytes()));
    }
}
